# Arcanum UAP hotfixes

[![Alpha build](https://github.com/Dergash/arcanum-uap-hotfixes/actions/workflows/alpha-build.yml/badge.svg)](https://github.com/Dergash/arcanum-uap-hotfixes/actions/workflows/alpha-build.yml)

Unofficial hotfixes for the [Unofficial Arcanum Patch](https://terra-arcanum.com/drog/uap.html)

While UAP does a great job of fixing an enourmous amount of various Arcanum bugs, after countless of walkthroughs some issues are still discovered.  
This hotfix intends to address them in games with UAP 2.0.2 installed.

See [changelog](./CHANGELOG.md) for the full list of fixes.

If you only interested in reading the restored dialogue, check [spoilers](./SPOILERS.md).

## Installation

Download archive with latest release:

| Version | Download link |
| --- | --- |
| Vanilla | [uap-hotfixes.zip](https://github.com/Dergash/arcanum-uap-hotfixes/releases/latest/download/uap-hotfixes.zip) |
| [Arcanum CE](https://github.com/alexbatalov/arcanum-ce) | [uap-hotfixes-ce.zip](https://github.com/Dergash/arcanum-uap-hotfixes/releases/latest/download/uap-hotfixes-ce.zip) |
| Optional grey area fixes | [uap-hotfixes-grey-legion.zip](https://github.com/Dergash/arcanum-uap-hotfixes/releases/latest/download/uap-hotfixes-grey-legion.zip) |

Unpack the archive into your `Arcanum` folder

To verify that hotfixes were unpacked corretly, your Arcanum folder should look like this:
```
modules/Arcanum.PATCH8
Arcanum.exe
Arcanum8.dat
dinput.dll
engine_fixes.asi
```

`dinput.dll` and `engine_fixes.asi` aren't needed for Arcanum CE-based games

## Does it require a new save file?

Generally no, it should be safe to install midgame.  
Be sure to clear out cache (files with randomly generated names in `Arcanum\modules\Arcanum\maps` folder), otherwise you won't see some changes.  
In case of item changes for sold items, you might need to refresh shopkeepers inventory to see the changes (wait for a day without shopkeeper present on screen).  

## Compatibility

### [Arcanum CE Restored](https://discord.gg/gwqBeKfFvc), [Arcanum Renaissance](https://github.com/cdomergue/arcanum-modern)

Hotfixes are already included and you don't need to install this mod separately  
Take note that those mods follow their own release schedule  

### [Arcanum CE](https://github.com/alexbatalov/arcanum-ce), [Arcanum CE.combat](https://github.com/zsogg/arcanum-ce.combat)

Game fixes are compatible so you can install this mod on top of them  
Engine fixes aren't compatible but I post all my investigations on engine bugs in [Arcanum CE](https://github.com/alexbatalov/arcanum-ce/issues) repo so other projects could port them

### Vanilla 1.0.7.4

You need to have [UAP 2.0.2](https://terra-arcanum.com/drog/uap.html) installed for these hotfixes to work

### Arcanum Multiverse, Grand Fix

I haven't played with Grand Fix for many years and do not play with Multiverse Edition at all, so at this moment can't confirm if these fixes are compatible with them.

## ✅ Usage Restrictions

I believe this work to be falling under "fair use" and do not intend to profit from it.
As such, everyone is free to use work in this repository as they see fit.

Incorporation of these fixes into other fix packs is allowed and though I'll be grateful for mentioning me, it is not strictly required.

## 🙏 Acknowledgements

- Troika Games for this amazing game
- [Drog Black Tooth](https://terra-arcanum.com/drog) for his many years of work on patching and polishing the game
- [Alexander Batalov](https://github.com/alexbatalov) for his work on [arcanum-ce](https://github.com/alexbatalov/arcanum-ce) which helped me with fixing various engine bugs 
- [Arcanum Discord community](https://discord.gg/KT7sRzY) for all their suggestions and reports
