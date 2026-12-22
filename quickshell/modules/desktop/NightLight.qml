import Quickshell.Io
import qs.services

Process {
    // hyprsunset gives the colours back when it ends, and it must not outlive the shell.
    command: ["setpriv", "--pdeathsig", "TERM", "hyprsunset", "-t", "4200"]
    running: Macd.settings.nightLight ?? false
}
