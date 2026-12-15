# 🟣 MCP Server & AI Agents

A secure and direct bridge for artificial intelligence models to read and create mind maps on your machine.

### ⚡ Easy one-click connection

You don't need to edit complex configuration files. You can connect your agents directly from the application:

1. Go to the menu `🤖 Artificial Intelligence` → `🔌 Connect MMCelt with my AIs...`.
2. MMCelt will automatically look for installed terminal assistants on your machine (Claude Code, Codex CLI, and Antigravity CLI).
3. Click the **Connect** button next to the assistant you wish to use. Done!
4. If the assistant is installed in another folder, click **📂 Change path...** on its card and choose its program. MMCelt will remember it; **Use detection** goes back to automatic search.

5. If you use several accounts of the same agent, each one appears on its own card with the name of its folder (for example, account «.claude2»). MMCelt finds them by itself: it looks at the folders in your home folder named like the agent's folder followed by something else, and at the ones that CLAUDE_CONFIG_DIR or CODEX_HOME point to. **Connect** registers MMCelt in that account, and when you send a map the console opens with it. If an account is somewhere else, click **Add account** and choose the agent and its folder; **Remove account** stops showing it without deleting anything. Antigravity CLI (agy) only uses its default account: it has no documented way to choose another configuration folder, so a manually added account would not be used.

If you install a new assistant later, simply reopen that window: detection runs each time you open it. The “Connected” state guarantees that the assistant knows where to find MMCelt and how to communicate with it using `--mcp-server`.

By default, the agent asks your permission every time it wants to use an MMCelt tool. The **Let the agent use MMCelt's tools without asking** checkbox is one setting for all agents. When it is ticked, MMCelt approves the tools when connecting: in Codex CLI it writes into its `config.toml` the approval of MMCelt's tools and trust in the work folder, and in Claude Code it adds the `mcp__mmcelt__*` rule to the `.claude/settings.local.json` file of the work folder. In Antigravity CLI it changes nothing. The checkbox starts unticked. When you tick or untick it, MMCelt reconnects at once, with the new permission, the agents already connected to the work folder, and reports it in the status bar. When you untick it, MMCelt removes the `mcp__mmcelt__*` rule from Claude Code and the `default_tools_approval_mode = "approve"` line from Codex CLI; if you had written another value in that key by hand, it keeps it. Only Codex CLI's trust in the folder stays: to remove it, open Codex's `config.toml`, in the `.codex` folder of your home folder (or the one `CODEX_HOME` points to), and delete the work folder's `projects` section or its `trust_level` line. Claude Code will still ask once whether you trust the folder: answer yes. Reconnecting Codex CLI keeps the approvals of each tool and the other settings in its MMCelt section.

### ⚙️ Manual configuration and embedded server

To manually configure your MCP client, add this entry to its JSON configuration:
```json
{
  "mcpServers": {
    "mmcelt": {
      "command": "C:/path/to/mmcelt.exe",
      "args": ["--mcp-server"],
      "env": { "MMCELT_WORKSPACE": "C:/path/to/your/project" }
    }
  }
}
```

The MCP server is **embedded inside the MMCelt executable itself**: it requires no external runtime or extra dependencies.

### 🛡️ Complete security: workspace folder and backups

Your peace of mind comes first. When an AI assistant collaborates with MMCelt, **it is strictly restricted to reading and writing inside your project folder**. This boundary is defined by the `MMCELT_WORKSPACE` environment variable.

Any attempt by the AI to access folders outside this workspace will be immediately rejected. And for additional safety:
- **Automatic backup copies:** Before an agent overwrites a map you have worked on, or its document for the AI, MMCelt saves a copy in `Work with agents/Backups`, in one folder per map and with the date and time in the name (for instance `plan 2026-12-15 16.11.05.mmcelt`), which opens directly in MMCelt. The 10 most recent copies of each file are kept; the number is changed in `preferencias.json`, with `copias_de_seguridad_por_archivo`. If you disagree with the changes, your prior work remains completely intact.
- **Respect for your ideas:** The AI can suggest new branches and links, but it will **never delete or move** nodes you created: it can only delete leaves it created itself that nobody has touched, and anything else it wants to remove it marks as Dismissed so that you decide. Everything suggested by the AI is visually marked as “AI generated” so you always decide whether to approve or correct it.

### 🔨 The 6 official MCP server tools

The assistant has six official tools designed specifically to collaborate with you:

- `mmcelt_workspace_info`: Checks which folder is authorized and which `.mmcelt` maps exist in it. This is the first tool it checks so it never invents paths.
- `mmcelt_create_mindmap`: Creates new mind maps in `.mmcelt` format.
- `mmcelt_read_mindmap`: Reads the structure of your map, notes, and open questions.
- `mmcelt_sync_ai_progress`: Develops the map by adding nodes with their roles, priorities, and relationships. It also renames nodes, removes tags and deletes its own untouched drafts. In its last delivery it sets `work_finished: true`, which tells MMCelt to lift the map lock.
- `mmcelt_get_human_feedback`: Reads your corrections and directives before modifying sensitive areas. Paths the AI itself dismissed and corrections it has already handled arrive separately, as pending your review, not as your orders.
- `mmcelt_export_ai_markdown`: Converts the map into a structured summary in Markdown.

### 🌱 If you created the map yourself: total respect for your authorship

The agent can expand your map, but never replace it. It adds nodes with their roles and tags, and creates connections between separate branches.
Everything it adds is born marked as AI generated, cannot sign anything as approved by you, and will never reconnect a path you marked as discarded.

### 🏷️ Nodes with the same name

In a decision map it is natural to repeat common words (such as “Yes”, “No”, or “Pending”) across different branches. If the AI requests modifying a node by specifying only an ambiguous name, MMCelt rejects the call and returns the unique identifiers of each match so the AI can clarify exactly which node it intended to modify. This avoids unwanted confusion.

### 🧭 What if you don't have assistants installed in your terminal?

Do not worry: MMCelt is fully useful even without any agent installed in your terminal. You can work with web services such as ChatGPT, Claude.ai, or Gemini in your browser using the menu options `🤖 Artificial Intelligence` → `📋 Copy Master Prompt for AI...` or `💾 Export .md File for AI...`. Then simply paste the response into `🤖 Artificial Intelligence` → `📥 Import from AI (ChatGPT, Claude, Gemini)...` to transform the text into visual nodes instantly.
