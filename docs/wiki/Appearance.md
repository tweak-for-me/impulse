<p align="center">
  <img src="images/themes.webp" width="520" alt="Four Impulse themes: the default, red glass, a game background and black and white, alongside the phone panel">
</p>

## Match the theme to each game
<!-- open: settings-appearance -->

Open **Settings > Appearance**. Set **Background** to **Game banner** and **Accent** to **Auto**. Adjust **Blur** and **Dim** until the text is easy to read.

![Auto accent and Game banner selected in Appearance](images/theme.webp)

Switch games in the sidebar. The background and accent now follow the artwork. The separate **Game banner** switch under **Layout** only controls the title area.

![The same preset picks blue for Deep Rock Galactic and coral for Crimson Desert](images/game-colors.webp)

## Make glass panels easier to read

Pick **Subtle** or **Glass** under **Surface**, then open **Details**. **Flat** hides these controls.

![Glass selected with Details expanded](images/surface.webp)

- Raise **Veil** to make panels more opaque, or **Frost** to blur what's behind them.
- Use **Pop veil** and **Pop frost** to change just the menus and dialogs.
- On **Glass**, lower **Lens** if the edges bend the image too much.

## Add a theme with its own light and weather

Choose **More themes** under **Presets**, or open **Themes** in **Browse plugins**. After you install one, press **Use it** to try it on the whole app. **Esc** brings your look back, **Keep** saves the new one.

Its effects follow **Motion**: **Reduced** keeps them still, **None** takes them away. They stop while Impulse is in the background. To make a theme of your own, read [Drawing with shaders](https://github.com/tweak-for-me/impulse/blob/master/plugins/SHADERS.md).

## Override a color

Open **Color > Advanced > Colors**. The default page is black already. In another theme, set **Page** to `#000000` and press **Enter**. Leave **Text** and the other colors on **Derived**. Clear a field to undo its override.

![Page set to black while the other colors stay derived](images/colors.webp)

## Use your own fonts

Open **Advanced** at the bottom of Appearance. Type a family name to filter installed fonts. Pick **Interface font** and **Mono font** separately, or choose **Default** to undo either change.

![Interface and mono font pickers above the theme sharing buttons](images/fonts.webp)

To use a font without installing it in Windows, put its `.ttf` or `.otf` file in `%LOCALAPPDATA%\Impulse\locales\fonts` and restart Impulse. [Paired devices](Privacy.md#paired-phones-and-browsers) can download custom fonts used by the theme.

## Save or share a theme

Enter a name next to **Presets** and click **Save** before trying another look.

To share it, use **Advanced > Theme file > Copy JSON**. On the other PC, **Paste JSON** replaces the current look. Copy custom fonts and background files separately.
