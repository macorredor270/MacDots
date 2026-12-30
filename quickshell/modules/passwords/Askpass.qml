import Quickshell
import Quickshell.Io

// Dialog of `mac askpass`: sudo asks, this answers through a socket only this user can open.
Scope {
    id: root

    readonly property string runtimeDir: Quickshell.env("XDG_RUNTIME_DIR")
    property Socket client: null
    property string message

    function answer(socket: Socket, password: var): void {
        if (!socket || !socket.connected)
            return;
        socket.write(JSON.stringify({
            password
        }) + "\n");
        socket.flush();
        socket.connected = false;
    }

    function finish(password: var): void {
        const socket = client;
        client = null;
        message = "";
        answer(socket, password);
    }

    SocketServer {
        active: root.runtimeDir !== ""
        path: root.runtimeDir ? `${root.runtimeDir}/macdots-askpass.sock` : ""

        handler: Socket {
            id: socket

            parser: SplitParser {
                onRead: line => {
                    if (socket === root.client)
                        return;
                    if (root.client) {
                        root.answer(socket, null);
                        return;
                    }
                    let parsed;
                    try {
                        parsed = JSON.parse(line);
                    } catch (error) {
                        root.answer(socket, null);
                        return;
                    }
                    if (!parsed || typeof parsed !== "object" || typeof parsed.message !== "string") {
                        root.answer(socket, null);
                        return;
                    }
                    root.message = parsed.message.slice(0, 512);
                    root.client = socket;
                }
            }

            onConnectedChanged: {
                if (!connected && root.client === socket) {
                    root.client = null;
                    root.message = "";
                }
            }
        }
    }

    LazyLoader {
        active: root.client !== null

        PasswordDialog {
            message: root.message

            onCancelled: root.finish(null)
            onSubmitted: password => root.finish(password)
        }
    }
}
