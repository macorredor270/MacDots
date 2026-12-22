import QtQuick
import Quickshell
import Quickshell.Io

// Dialog of `mac askpass`: sudo asks, this answers through a socket only this user can open.
Scope {
    id: root

    property Socket client: null
    property string message

    function answer(socket: Socket, password: var): void {
        socket.write(JSON.stringify({
            password
        }) + "\n");
        socket.flush();
    }

    function finish(password: var): void {
        const socket = client;
        client = null;
        answer(socket, password);
    }

    SocketServer {
        active: true
        path: `${Quickshell.env("XDG_RUNTIME_DIR")}/macdots-askpass.sock`

        handler: Socket {
            id: socket

            parser: SplitParser {
                onRead: line => {
                    if (root.client) {
                        root.answer(socket, null);
                        return;
                    }
                    root.message = JSON.parse(line).message;
                    root.client = socket;
                }
            }

            onConnectedChanged: {
                if (!connected && root.client === socket)
                    root.client = null;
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
