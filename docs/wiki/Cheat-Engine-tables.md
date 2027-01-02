A `.CT` file is a Cheat Engine table. It holds controls, values and sometimes scripts for a specific game. Impulse runs it in the background using **Cheat Engine 7.7 or newer**.

## Import your first table

Enable **CE tables** in **Settings > Sources**. Choose your Cheat Engine folder if asked. Open the game and select **CE tables**.

![CE tables beside Wand trainers](images/tables.webp)

Click **Import table** or drop one or more `.CT` files onto the window. Each file has its own result. A file you already imported stays where it was.

![Import table on a game with no table yet](images/import.webp)

Check the import summary. Entries marked **Not supported** won't work. Some entries require a parent to be on first.

**Only use tables you trust.** Lua can run code on your PC. If you're unsure about a table's scripts, choose **Keep them off**.

Click **Start game** or use your usual launcher. Once the game is running, click **Attach** to unlock the table's controls.

## Choose or find a table

Click **Use** beside a name match, or **Choose from your tables** to search by name, file or game. A similar name doesn't mean the table fits your game version. Hold Ctrl or Shift to pick several. The first one you pick becomes current. Switch between them above the mods.

**Find tables** searches the sites listed by your plugins. Check the name before you click **Search**. Open a result and click **Add** beside the file you want. This doesn't trust its code or link it to a game. Click **Use it for** to link it.

## Organize your tables

In **Settings > Sources > Cheat Engine**, click **New group**. Pick a game to bring in its ungrouped tables and future imports. Drag tables to a group or choose **Move to group**. **Ungroup** keeps the game's list.

**Use for a game** lets games share a table, including its hotkeys, pins and collections. **Remove from this game** keeps the table. **Delete** removes it from all games, along with those settings, but leaves your original file alone.

## Update a table without losing your hotkeys

Stop the trainer. In **Settings > Sources**, find the table under **Cheat Engine** and choose **Replace with a newer file**. Pick the new `.CT`, check which mods match and click **Replace**. Only matching mods keep their hotkeys, pins and collections.

## Use a table alongside Wand

Start the Wand trainer first. Switch to **CE tables**, click **Attach** and confirm. Both stay active when you switch tabs, including their [hotkeys](Hotkeys-and-collections.md). Avoid changing the same value in both.
