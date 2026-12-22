import QtQuick
import Quickshell
import Quickshell.Services.Polkit
import qs.services

// Asks for the password when an application needs administrator rights.
Scope {
    PolkitAgent {
        id: agent
    }

    LazyLoader {
        active: agent.isActive

        PasswordDialog {
            readonly property AuthFlow flow: agent.flow

            busy: !(flow?.isResponseRequired ?? false)
            error: flow?.failed ? I18n.tr("password.wrong") : flow?.supplementaryIsError ? flow.supplementaryMessage : ""
            message: flow?.message ?? ""
            secret: !(flow?.responseVisible ?? false)

            onCancelled: flow?.cancelAuthenticationRequest()
            onSubmitted: answer => flow?.submit(answer)
        }
    }
}
