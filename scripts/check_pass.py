#!/usr/bin/env python3
"""Verifica la contraseña del usuario contra PAM (para la pantalla de bloqueo).

Lee la contraseña de stdin (una línea). Exige éxito en pam_authenticate Y
en pam_acct_mgmt: una cuenta bloqueada por faillock, expirada o restringida
no debe desbloquear aunque la contraseña sea correcta. Sin fallback a
unix_chkpwd, que se saltaba esa política.

Exit 0 = contraseña válida y cuenta utilizable. Exit 1 = cualquier otra cosa.
"""
import ctypes
import ctypes.util
import os
import pwd
import sys

PAM_SUCCESS = 0
PAM_PROMPT_ECHO_OFF = 1
PAM_CONV_ERR = 19  # PAM_CONV_ERR


def _log(line: str) -> None:
    """Diagnóstico sin contraseñas ni datos derivados: servicio y códigos PAM."""
    try:
        from datetime import datetime

        d = os.path.join(os.path.expanduser("~"), ".local", "state", "typetest")
        os.makedirs(d, mode=0o700, exist_ok=True)
        path = os.path.join(d, "pass-check.log")
        fd = os.open(path, os.O_WRONLY | os.O_APPEND | os.O_CREAT, 0o600)
        os.fchmod(fd, 0o600)  # también si ya existía con 0644
        with os.fdopen(fd, "a", encoding="utf-8") as f:
            f.write(f"{datetime.now().isoformat(timespec='seconds')} {line}\n")
    except Exception:
        pass


def verify_pam(username: str, password: str) -> bool:
    pam_path = ctypes.util.find_library("pam") or "libpam.so.0"
    libc_path = ctypes.util.find_library("c") or "libc.so.6"
    try:
        libpam = ctypes.CDLL(pam_path)
        libc = ctypes.CDLL(libc_path)
    except OSError:
        return False

    class PamHandle(ctypes.Structure):
        pass

    class PamMessage(ctypes.Structure):
        _fields_ = [("msg_style", ctypes.c_int), ("msg", ctypes.c_char_p)]

    class PamResponse(ctypes.Structure):
        _fields_ = [("resp", ctypes.c_char_p), ("resp_retcode", ctypes.c_int)]

    CONV_FUNC = ctypes.CFUNCTYPE(
        ctypes.c_int,
        ctypes.c_int,
        ctypes.POINTER(ctypes.POINTER(PamMessage)),
        ctypes.POINTER(ctypes.POINTER(PamResponse)),
        ctypes.c_void_p,
    )

    class PamConv(ctypes.Structure):
        _fields_ = [("conv", CONV_FUNC), ("appdata_ptr", ctypes.c_void_p)]

    libc.calloc.argtypes = [ctypes.c_size_t, ctypes.c_size_t]
    libc.calloc.restype = ctypes.c_void_p
    libc.malloc.argtypes = [ctypes.c_size_t]
    libc.malloc.restype = ctypes.c_void_p
    libc.memmove.argtypes = [ctypes.c_void_p, ctypes.c_void_p, ctypes.c_size_t]
    libc.memset.argtypes = [ctypes.c_void_p, ctypes.c_int, ctypes.c_size_t]
    libc.free.argtypes = [ctypes.c_void_p]
    libc.free.restype = None

    libpam.pam_start.argtypes = [
        ctypes.c_char_p,
        ctypes.c_char_p,
        ctypes.POINTER(PamConv),
        ctypes.POINTER(ctypes.POINTER(PamHandle)),
    ]
    libpam.pam_start.restype = ctypes.c_int
    libpam.pam_authenticate.argtypes = [ctypes.POINTER(PamHandle), ctypes.c_int]
    libpam.pam_authenticate.restype = ctypes.c_int
    libpam.pam_acct_mgmt.argtypes = [ctypes.POINTER(PamHandle), ctypes.c_int]
    libpam.pam_acct_mgmt.restype = ctypes.c_int
    libpam.pam_end.argtypes = [ctypes.POINTER(PamHandle), ctypes.c_int]
    libpam.pam_end.restype = ctypes.c_int

    pw_bytes = password.encode("utf-8")

    @CONV_FUNC
    def conv(num_msg, msg, resp, _appdata):
        arr_ptr = libc.calloc(num_msg, ctypes.sizeof(PamResponse))
        if not arr_ptr:
            return PAM_CONV_ERR
        arr = ctypes.cast(arr_ptr, ctypes.POINTER(PamResponse))
        for i in range(num_msg):
            style = msg[i].contents.msg_style
            # Solo respondemos a prompts de contraseña sin eco. Otros
            # prompts (usuario, 2FA...) quedan con resp=NULL → PAM deniega,
            # que es el comportamiento seguro para un locker.
            if style == PAM_PROMPT_ECHO_OFF:
                buf = libc.malloc(len(pw_bytes) + 1)
                if not buf:
                    libc.free(arr_ptr)
                    return PAM_CONV_ERR
                ctypes.memmove(buf, pw_bytes, len(pw_bytes))
                ctypes.memset(buf + len(pw_bytes), 0, 1)
                arr[i].resp = ctypes.cast(buf, ctypes.c_char_p)
                arr[i].resp_retcode = 0
        resp[0] = arr
        return 0

    pamh = ctypes.POINTER(PamHandle)()
    pam_conv = PamConv(conv, None)

    # Un solo servicio: system-auth (pila de escritorio de Arch, con
    # faillock). Probar también "login" duplicaba el conteo de faillock
    # por intento (2 fallos en vez de 1) y bloqueaba la cuenta incluso
    # con la contraseña correcta tras un par de intentos.
    for service in (b"system-auth",):
        ret = libpam.pam_start(
            service, username.encode("utf-8"), ctypes.byref(pam_conv), ctypes.byref(pamh)
        )
        if ret != 0:
            _log(f"svc={service.decode()} start_ret={ret}")
            continue
        auth_ret = libpam.pam_authenticate(pamh, 0)
        acct_ret = 0
        if auth_ret == PAM_SUCCESS:
            acct_ret = libpam.pam_acct_mgmt(pamh, 0)
        libpam.pam_end(pamh, auth_ret if auth_ret != PAM_SUCCESS else acct_ret)
        _log(
            f"svc={service.decode()} auth_ret={auth_ret} acct_ret={acct_ret}"
        )
        if auth_ret == PAM_SUCCESS and acct_ret == PAM_SUCCESS:
            return True

    return False


def main():
    # Se admite contraseña vacía (cuentas nullok): PAM decide. TS envía
    # siempre la línea terminada en '\n', así que EOF inmediato significa
    # intento vacío explícito, no ausencia de datos.
    password = sys.stdin.read().rstrip("\r\n")

    username = pwd.getpwuid(os.getuid()).pw_name
    sys.exit(0 if verify_pam(username, password) else 1)


if __name__ == "__main__":
    main()
