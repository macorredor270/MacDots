import Quickshell
import Quickshell.Services.Polkit
import qs.services
import qs.utils

// Asks for the password when an application needs administrator rights.
Scope {
    PolkitAgent {
        id: agent
    }

    LazyLoader {
        active: agent.isActive

        PasswordDialog {
            readonly property AuthFlow flow: agent.flow

            readonly property int locked: Units.minutesLocked(flow?.supplementaryMessage ?? "")

            busy: !(flow?.isResponseRequired ?? false)
            error: locked ? I18n.tr("password.locked", locked) : flow?.failed ? I18n.tr("password.wrong") : flow?.supplementaryIsError ? flow.supplementaryMessage : ""
            message: !flow?.supplementaryIsError && !locked && flow?.supplementaryMessage ? `${flow.message ?? ""}\n${flow.supplementaryMessage}`.trim() : (flow?.message ?? "")
            secret: !(flow?.responseVisible ?? false)

            onCancelled: flow?.cancelAuthenticationRequest()
            onSubmitted: answer => flow?.submit(answer)
        }
    }
}
