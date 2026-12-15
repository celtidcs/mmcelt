# 📤 'Send to...', Agent Console & Live Watch

'Send to...' sets up a supervised session with a coding agent and keeps the loop closed. If the target has an official console, the conversation happens there; if it only speaks MCP, MMCelt leaves everything prepared and the agent picks it up from its own interface. Either way, the work comes back to the mind map through the MMCelt MCP server.

### 👁️ Picking an agent does not send anything yet
Clicking an agent opens a **preview** of the complete prompt, split into four blocks:

1. **MMCelt contract** (read-only): the minimum integrity rules. Discover the authorised workspace, read human decisions before writing, never edit the `.mmcelt` file by hand, and report progress through MCP. It is shown protected so it cannot be deleted by accident.
2. **Common project rules** (read-only): your neutral profile, the same one for every agent.
3. **Mind map context** (read-only): produced by the AI export. You change it in the map, which is its source of truth.
4. **Task for this session** (read-only): what you want done now. It is kept from one session to the next until you change it.

No block is editable in the preview. Rules and task are written in `✏️ Edit` → `🧭 Project and instructions for AI`, on the **Instructions** and **Task templates** tabs. That window saves them to the project when you close it, and `Save as common rules` saves the rules to `.mmcelt/instrucciones-agente.md` without closing it. If the task is empty, the preview says so, does not let you confirm and offers `Configure task...`, which opens that window on the task tab; when you close it, whether you save or cancel, the preview comes back for the same agent with the task you have just written. `Cancel` saves nothing, exports nothing, watches nothing and creates no send folder.

### ⚖️ Precedence stated inside the prompt itself
Human corrections in the map **>** MMCelt contract **>** project rules **>** task for this session.

### 📚 Native instructions: only included once you accept them
If the project root holds `AGENTS.md`, `CLAUDE.md` or `GEMINI.md`, the preview lists them with their status, but **does not add them automatically**. Each file is accepted separately on the **Instructions** tab of that same window, with `Accept this version`, and from then on its content is added to the common rules of the prompt. If the file changes afterwards, the acceptance no longer applies: it shows as `Modified source; another review is required` and is not included until you accept it again.

### 🚀 What happens when you confirm
The button states what will actually happen: `Start in console` when MMCelt has located the agent console, and `Prepare for MCP` when there is none. In that second case the preview warns you beforehand, with a highlighted notice above the agent name. If the destination is Claude Code, it also warns that Claude Code will ask once whether you trust the folder: answer yes.

**With a console**, the order is fixed, and every step must succeed before the next one runs:

1. **Saves the mind map** to its `.mmcelt` file.
2. **Exports the AI document** next to the map, with the `_AI.md` suffix.
3. **Writes the send folder**.
4. **Opens the agent console** in the project folder.
5. **Starts watching** the map.

If the console never opens, MMCelt **does not claim it was sent**, does not start watching, and marks the send as failed in its folder.

**Without a console** —an agent whose MCP server is registered but whose executable MMCelt cannot find— everything else still happens: it saves the map, exports the `_AI.md`, writes the send folder and starts watching. Only the fourth step is skipped, and the send stays in the **prepared** state instead of started, because MMCelt launched nothing. The agent picks the work up from its own interface and reports back through MCP like any other.

### 🗄️ A project from an older version is not touched just by looking at it
A folder used with an earlier version does not have `.mmcelt/configuracion.json` yet. Opening the preview **does not create it**: the prompt is composed in memory and nothing is written to disk. The project identity is written when you confirm, which is the explicit gesture. If you cancel, the folder stays exactly as it was.

### 🗂️ The send folder, inside `Work with agents`
Every confirmation creates, in `Work with agents/Sent requests` inside the work folder, a folder named after the date and time, the agent and the map, for example `2026-12-15 16.11 Codex CLI - plan`. Inside it there are three files:

- `Request.txt`: the task exactly as you wrote it.
- `Full instructions for the agent.md`: the exact prompt you approved, character for character.
- `Send details.json`: format version, identifier, UTC date, agent, map path, detected and merged sources, prompt size, task and state (prepared, started, failed or finished, once the agent delivers its final work).

`Work with agents` also holds `Request history.txt`, with every send in order and in plain text, dated in your computer's local time, the `Backups` folder and a `README.txt` that explains each item. The names follow the interface language. No passwords, keys, e-mail addresses or account identifiers are written. It is local material of yours.

### 🔁 Repeat a session
Open the agent console in the project folder and ask it to read the `Full instructions for the agent.md` file in the folder of that send. It receives exactly what it got the first time, with no clipboard and no need to remember what you typed. Handy to reproduce a failure and to compare how two agents answer the same task.

### 🔑 Accounts come from the CLI, not from MMCelt
MMCelt never asks for, stores or transforms credentials. It relies on the session you already have authenticated in `claude`, `codex` or `agy`. It uses no paid API, picks no model and decides no billing.

### 🔗 MCP and console are two separate capabilities
The 'Send to...' menu marks every agent with an icon:

- ✨ **Console and MCP**: it can talk to you and report back to the map.
- 🖥 **Console only**: MMCelt found its executable, but MCP is not registered yet.
- 🔗 **MCP only**: it can report back, but MMCelt cannot open a console for it.
- 🔌 **Neither of the two**.

An agent listed as MCP-connected **does not mean** a console can be opened for it.

### 🌌 Official Console Agents (CLI)
MMCelt exclusively retains the three official terminal clients: **Claude Code**, **Codex CLI**, and **Antigravity CLI (agy)**. Graphical and non-official clients have been retired to ensure that only verified and straightforward options are provided.

### 💻 Where it is verified and where it is only implemented
- **Windows**: this is the platform with a verified route. It opens a fresh console window directly on the agent executable. To locate it, `PATHEXT` wins: if an npm install left an extensionless Unix script next to the `.cmd` launcher, the launcher is chosen, because it is the only one Windows can run.
- **Linux**: implemented, but **there is no verified real route yet**. It uses the first known terminal it finds among `x-terminal-emulator`, `gnome-terminal`, `konsole` and `xfce4-terminal`. If none exists, it says so and launches nothing.

### 🔒 The map is locked while the agent works
From the moment you confirm the send, the map cannot be edited: if you and the agent change the same file at once, one of you loses work. You can still view it, move around, select nodes, search and export, and the bottom bar says an agent is working. The lock lifts when the agent says it has finished: it marks its last delivery (`work_finished: true`) and MMCelt loads that final map. If the agent fails or never says so, the **Take back control** button in the bar removes the lock. If the send fails before the agent is launched, the lock is removed automatically.

### 🔄 Automatic closed-loop reload
When an agent updates the map on disk through `mmcelt_sync_ai_progress`, MMCelt notices immediately and the canvas reloads on its own, showing the new nodes, states and priorities.

### 🛡️ Protection of unsaved local changes
If you are editing the map and have pending changes, automatic reload pauses so your work is never overwritten. It resumes as soon as you save with `Ctrl + S`.

### 🛑 How to stop watching, and how to stop the console
Watching ends cleanly when you use `Stop tracking` in the artificial intelligence menu, create a new map with `Ctrl + N`, open another file from the `File` menu, or close the application.

The agent console is a **separate process**: you close it in its own window. Stopping the watch does not close the console, and closing the console does not delete the send folder.
