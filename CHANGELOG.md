# Version 1.3.0

# Version 1.2.1

## Regression fixes

### 1.2.0 incorrectly packed Arcanum module fixes causing them to not apply

In 1.2.0 `Arcanum.PATCH8` responsible for module-specific game fixes (maps, non-proto items, etc.) ended up in a wrong folder - ~~`Arcanum/modules/Arcanum/Arcanum.PATCH8`~~, when it supposed to be in `Arcanum/modules/Arcanum.PATCH8`.

## Regular fixes

### [Bates mansion courtyard erroneously uses Vendigroth music as ambient scheme which can overlap with actual music](https://github.com/Dergash/arcanum-uap-hotfixes/issues/68)
Commits: [865550e](https://github.com/Dergash/arcanum-uap-hotfixes/commit/865550ec378d42773460a4cb1e9ec4984eeaa807)  
Reported by: fatty.mcfatfat

Sound schemes for map sectors supposed to have two tracks - one music and one ambient.  
One sector in front of Bates mansion erroneously used two music tracks, where ambient was assigned to Vendigroth theme, which under certain conditions could overlap with the main music theem.

### [Ashbury cemetery area erroneously uses Dernholm music](https://github.com/Dergash/arcanum-uap-hotfixes/issues/74)
Commits: [9aaf3ca](https://github.com/Dergash/arcanum-uap-hotfixes/commit/9aaf3caf35ea8f2626ed8ccb0ae3b4e19e11331f)

It's supposed to be `M.Town #400` but erroneously was assigned as `M.City (Dernholm) #700`

That affects only outside of fenced area, as inside the cemetary fence there should be no music.

### [The Sour Barnacle in Blackroot has a door which breaks sound scheme](https://github.com/Dergash/arcanum-uap-hotfixes/issues/78)
Commits: [b39644b](https://github.com/Dergash/arcanum-uap-hotfixes/commit/b39644bb2aa0ae7e36d24609457995f3d22ea279)

Side door to Sour Barnacle was missing tile scripts so if you entered through that door there was no ambient sound.
Also, if you entered through the regular door, but exited through the side door, pub ambient sounds would stick with you until you change sectors.

### [Annabelle's Galley pub and blacksmith in Blackroot lack ambient sound scheme](https://github.com/Dergash/arcanum-uap-hotfixes/issues/79)
Commits: [31e3aab](https://github.com/Dergash/arcanum-uap-hotfixes/commit/31e3aabed84920004fbc88290e017b9b33a55a0d)

Usually pubs and blacksmiths play their own ambient sound scheme enabled through the tile scripts, but in those two places there were none.

### [Shrouded Hills south-east sector erroneously uses town music as ambient sounds, causing overlapping tracks](https://github.com/Dergash/arcanum-uap-hotfixes/issues/69)
Commits: [12db376](https://github.com/Dergash/arcanum-uap-hotfixes/commit/12db376527d7b78b49921bb7b5deae924107e672)  
Reported by: fatty.mcfatfat

Sound schemes for map sectors supposed to have two tracks - one music and one ambient.  
One of the sectors erroneously used `M.Town #400` music as an ambient scheme, which overlapped with actual sector music `M.Village #300`.

# Version 1.2.0

## Engine fixes

### [Mrs. Cameron of Blackroot stuck sleepin in bed indefinitely (also some other NPCs)](https://github.com/Dergash/arcanum-uap-hotfixes/issues/11)
Commits: [425bbd6](https://github.com/Dergash/arcanum-uap-hotfixes/commit/425bbd6fec99ddbef7be9c7d3bad0c997450ceab), [6692944](https://github.com/Dergash/arcanum-uap-hotfixes/commit/6692944ca1b6ec2ab2f48bf79ce1816852d42b7e)  

Arcanum engine has a problem in how night/day standpoints are handled for NPCs that set to wander around - under certain conditions, they enter the bed and never leave it after, with Mrs. Cameron of Blackroot been notorious example.  

Now it should be fixed.

### [Some voiced lines fail to play in game](https://github.com/Dergash/arcanum-uap-hotfixes/issues/41)
Commits: [e6a1620](https://github.com/Dergash/arcanum-uap-hotfixes/commit/e6a1620618b7608e92cc1ad00ee0fd3e90ec00b0)  

Most notorious case is in Bates dialogue after you return from BMC, which is masterfully voice-acted, but unfortunately in-game it was silent.  
Another example is Virgil line at the start of the game.  

Arcanum engine has a bug where if the size of the file is exact multiple of 32KB, it fails to fetch.  
Just so it happens, some of the MP3s were perfect size for the bug to kick, which is why they were silent.  

All types of game resources were affected, although I'm unaware of any other case where it would be visibly affecting the game.

### [Rare save corruption where palette switch continiously crashes the game](https://github.com/Dergash/arcanum-uap-hotfixes/issues/45)
Commits: [7a308f1](https://github.com/Dergash/arcanum-uap-hotfixes/commit/7a308f1c095d580a6be878d3cde21d68abb94929)  
Reported by: fatty.mcfatfat  

Arcanum engine has a bug where attempting to copy a palette for an art asset that failed its cache lookup will cause a crash to desktop.  
In the save file reported, game crashed every time the player attempted to enter ground floor of BMC.  

Now such crashes should be fixed.

### [Slow performance (frequent loading-clock indicator) when moving or scrolling](https://github.com/Dergash/arcanum-uap-hotfixes/issues/65)
Commits: [cf5a5f2](https://github.com/Dergash/arcanum-uap-hotfixes/commit/cf5a5f217e6003cd0bfd3af2fcee73411aa27579)  
Reported by: [SCARaw](https://www.reddit.com/user/SCARaw/)  

Arcanum engine has a bug where destroyed objects do not properly clear all animation handles that referenced them.  
As a result, map sector where the destroyed object was retained in the sector cache indefinitely.  
Those stale sectors were constantly competing for the cache space with map sectors that your character actually need to navigate around.  
It is most noticable by the presence of "loading clock" indicator at the top right when your character moves.  

### [Master Educator add-on causes Follower tech skills to only get upgraded to Expert instead of Master](https://github.com/Dergash/arcanum-uap-hotfixes/issues/20)
Commits: [9e92147](https://github.com/Dergash/arcanum-uap-hotfixes/commit/9e92147961702579c94ee05a672e68afa92378ef)  
Reported by: sand2804  
Fix provided by: Jen - The Town Witch  

UAP has an optional add-on that allows for PC to train followers up to their own level of training compared to vanilla game, where they are trained to one level behind you.  
This is due to the fact the game segregates all skills into Basic Skills and Tech Skills, and UAP was only patching the basic skills.  
Now if you have Master Educator add-on installed, followers can train their tech skills to the Master level correctly.  

## Regular fixes

### [Daniel McPherson low reaction dialogue erroneously treats all non-humans as "long-lived"](https://github.com/Dergash/arcanum-uap-hotfixes/issues/24)
Commits: [ababe3e](https://github.com/Dergash/arcanum-uap-hotfixes/commit/ababe3eedaff63fd139df8746cc2a2e5f43ea79e)  
Reported by: sand2804  

Half-orcs and half-ogres are not long-lived races so shouldn't receive that particular line.

### [Companion of a fair lady reputation description doesn't mention persuasion bonus](https://github.com/Dergash/arcanum-uap-hotfixes/issues/27)
Commits: [cada73f](https://github.com/Dergash/arcanum-uap-hotfixes/commit/cada73fd40ed2225a831dd19981d7f2a55545fbe)  
Reported by: sand2804  

When having Lady Druella in your party, you also receive +5 persuasion bonus which was previously not mentioned in reputation description.

### [Travelling to Isle of Despair with Edward Teach dead should cost 5000gp but actually costs 0gp](https://github.com/Dergash/arcanum-uap-hotfixes/issues/30)
Commits: [f5c169f](https://github.com/Dergash/arcanum-uap-hotfixes/commit/f5c169fcad2842ed1ca5506621fb596735bbf335)  
Reported by: sand2804  

Dialogue file correctly checks for having the necessary amount but doesn't include instruction to actually take them from PC.

### [Dwarf PC can be blocked from progressing through main quest due to bug in Bates dialogue](https://github.com/Dergash/arcanum-uap-hotfixes/issues/22)
Commits: [708d3fe](https://github.com/Dergash/arcanum-uap-hotfixes/commit/708d3fed85d1ad688180e4429ff6cca93a364aed)  
Reported by: sand2804  

After doing saboteurs quest at Bates factory and asking Bates about attempts on his life and then exiting dialogue, dwarf PC no longer has option to talk about the ring cutting the entire interactions with him.

### [Kinky talk with Bunny at Madam Lil's was inaccessible for female PC despite having appropriate lines](https://github.com/Dergash/arcanum-uap-hotfixes/issues/34)
Commits: [a004f7d](https://github.com/Dergash/arcanum-uap-hotfixes/commit/a004f7d7ad68e9e59afb95dbb6cafed037c04e97)  

Four girls at Madam Lil's are available for both genders in vanilla game.  
All of them also have some kinky talk, with Alice and Cassie only having male-PC lines.  
Willow and Bunny have them for both genders, but only Willow had them working correctly in vanilla.  

### [Zoological Society Clerk had inverted check for Professor Fenwick](https://github.com/Dergash/arcanum-uap-hotfixes/issues/40)
Commits: [468b930](https://github.com/Dergash/arcanum-uap-hotfixes/commit/468b930e4d9ce276dee49099cb6da6842d4ee438)  

Option to ask about Professor Fenwick erroneously appeared when the quest to talk with him is not active, and disappeared after you actually get a quest to talk with him.

### [Tarant wise woman uses "Human Villager" name despite been a gnome](https://github.com/Dergash/arcanum-uap-hotfixes/issues/39)
Commits: [6817e0e](https://github.com/Dergash/arcanum-uap-hotfixes/commit/6817e0e87876503a69e8063486f28a0d9a547be8)  

She is of gnome race, and uses gnome race icon and gnome sprite, but before you talk with her game erroneously shows her name as "Human Villager".

### [David Witt have a broken dialogue if you kill the werewolf](https://github.com/Dergash/arcanum-uap-hotfixes/issues/25)
Commits: [105a0e9](https://github.com/Dergash/arcanum-uap-hotfixes/commit/105a0e9b40a5a1289df726348925ba5cb3ffb44c)  
Reported by: sand2804  

- If you kill the werewolf without talking with David first, he erroneously acts as if you already was given a quest
- In any case, two different "Hello David." PC responses were showing due to a script inconsistancies with regard to the quest of identifying the werewolf and the quest of finding the cure (which are separate)

### [Lycanthrope Restorative is prone to accidental consuming](https://github.com/Dergash/arcanum-uap-hotfixes/issues/13)
Commits: [0291548](https://github.com/Dergash/arcanum-uap-hotfixes/commit/0291548bb3e73f56080a503abaa3fed9a06ecaab)  
Reported by: [barbarbrick](https://www.flickr.com/people/163554572@N05/)  

Previously it was erroneously stacking with Heal Potions in the quickbar and prone to be consumed by accident; now it shouldn't be possible.

### [Potion of Dark Power, Grunwalde's Poison and Lethe Wyvern Venom can be accidentally consumed](https://github.com/Dergash/arcanum-uap-hotfixes/issues/28)
Commits: [3d0ff73](https://github.com/Dergash/arcanum-uap-hotfixes/commit/3d0ff73e0f31871543ad447fb034ffb25c825d36)  
Reported by: sand2804  

Previously they were erroneously stacking with regular poisons and also were drinkable; now they are not, preventing accidental consuming.  
I had considered for a bit if Grunwalde's Poison should be left drinkable as there is some unused dialogue meant for situations where you had the poison but "lost" it, though unfortunately there isn't enough in game engine to restore it.

### [Exiting Grunwald's dialogue early renders Tax Collector quest incompletable](https://github.com/Dergash/arcanum-uap-hotfixes/issues/50)
Commits: [0f5ba28](https://github.com/Dergash/arcanum-uap-hotfixes/commit/0f5ba28f19d1292b206d715532136d4d23c3a85b)  

If you exit Grunwald's dialogue without asking his name first time you speak with him, you can no longer obtain a poison from him due to dialogue error.

### [Grunwald has inaccessible dialogue for dumb characters](https://github.com/Dergash/arcanum-uap-hotfixes/issues/51)
Commits: [0f5ba28](https://github.com/Dergash/arcanum-uap-hotfixes/commit/0f5ba28f19d1292b206d715532136d4d23c3a85b)  

Grunwald actually has a response for dumb characters, and he even gives you some gold in the act of charity.  
It was inaccessible in-game due to mistake in the dialogue file.

### [Richard Leeks dont update "mentioned" questlog for dumb characters](https://github.com/Dergash/arcanum-uap-hotfixes/issues/55)
Commits: [2fa268c](https://github.com/Dergash/arcanum-uap-hotfixes/commit/2fa268c5ed5003568875cac030b4d437bc41aff2)  

For Dumb PCs when Richard Leeks mentions Drog Black Tooth quest, it fails to be recorded in the quest log due to a typo in dialogue file.

### [Lloyd Gurloes dont update "mentioned" questlog for dumb characters](https://github.com/Dergash/arcanum-uap-hotfixes/issues/56)
Commits: [350a381](https://github.com/Dergash/arcanum-uap-hotfixes/commit/350a381e096c9ede89302fab9e693cbfe579985a)  

For Dumb PCs when Lloyd Gurloes mentions pure ore quest, it fails to be recorded in the quest log due to a typo in dialogue file.

### [Thorvald has inaccessible lines due to non-existing strength check for dumb characters](https://github.com/Dergash/arcanum-uap-hotfixes/issues/54)
Commits: [dda8548](https://github.com/Dergash/arcanum-uap-hotfixes/commit/dda8548c00147def0fa41410738861ce5efb9654)  

Dumb characters were supposed to intimidate Thorvald into giving Wheel Clan spectacles if the had 15 Strength or higher, but such a check has to be done through script but erroneously were made in dialogue, so it was inaccessible in-game.

Thanks to [arcanum-ce.combat](https://github.com/zsogg/arcanum-ce.combat) for bringing it to my attention!

### ["Rorry Limes" line doesn't disappear after finishing painting heist](https://github.com/Dergash/arcanum-uap-hotfixes/issues/58)
Commits: [27b9b56](https://github.com/Dergash/arcanum-uap-hotfixes/commit/27b9b569ffcb767d69dad7637947a025fefd9939)  

After obtaining list of visitors to Gentlemen's Club from the doorman, "Rorry Limes" line never disappeared from his dialogue, now you should only be able to ask him about it once.

### [Quest to fix Vooriden altar given by priest conflicts with identical quest from Stringy Pete, causing broken dialogue, not awarding a fate point and leaving quest unfinished in the questlog](https://github.com/Dergash/arcanum-uap-hotfixes/issues/53)
Commits: [e484e8e](https://github.com/Dergash/arcanum-uap-hotfixes/commit/e484e8ee6663dbd779a61058467c1caadad54f24)  
Reported by: [SCARaw](https://www.reddit.com/user/SCARaw/)  

There are two quests to fix the altar in Vooriden, one is given by the priest in Vooriden and another by Stringy Pete.  
There will be a number of issues if you both of them active:
- PC line "I've returned with the altar stone..." is duplicated when you have the stone and both quests active
- Picking the response originating from Stringy Pete quest was not awarding the fate point
- Picking the response originating from the priest will leave Stringy Pete's quest as forever unfinished

Now it should be safe to complete both quests.

### [Dwarven PC has "You are a coward, like all dwarves." dialogue option when speaking with Jormund](https://github.com/Dergash/arcanum-uap-hotfixes/issues/32)
Commits: [3b3f8ad](https://github.com/Dergash/arcanum-uap-hotfixes/commit/3b3f8adcd09a5aee3cb3274e62272f0be954adac)  
Reported by: sand2804  

A racial check was missing, you were supposed to insult Jormund's clan instead if you yourself are dwarf.

### [Dumb characters don't receive quest to find M'in Gorad in the quest log and don't receive XP on completion](https://github.com/Dergash/arcanum-uap-hotfixes/issues/61)
Commits: [f6fa7f4](https://github.com/Dergash/arcanum-uap-hotfixes/commit/f6fa7f409f2965100d508891c86d3fce49d0fc66)  
Reported and fixed by: [arcanum-ce.combat](https://github.com/zsogg/arcanum-ce.combat)  

Typo in the dialogue caused game to erroneously set a flag meant for returning Thorvald to the Wheel Clan instead of updating the relevant quest, as a result it was not recorded in the quest log and XP was not awarded.

### [Bates gate guard can sometime give out an incompletable saboteurs quest to players who already destroyed Bates prototype](https://github.com/Dergash/arcanum-uap-hotfixes/issues/21)
Commits: [fc245db](https://github.com/Dergash/arcanum-uap-hotfixes/commit/fc245db96952890c303fd6759c2030c77cbbd6a3)  
Reported by: a_l0st_s0ul  

There are five lines that can lead to giving out the quest to stop saboteurs at Bates factory, but only one was correctly checking if you already destroyed the prototype, in which case Bates guard captain will call you out on dealings with Appleby.

Picking four other options gave out the quest but it was unfinishable (as in this case you are the saboteur).

Now it shouldn't be possible to obtain a quest to stop saboteurs if you already destroyed the prototype.

### [Myrth have inaccessible dialogue for female elves](https://github.com/Dergash/arcanum-uap-hotfixes/issues/52)
Commits: [8a09598](https://github.com/Dergash/arcanum-uap-hotfixes/commit/8a09598d764f54fff9b5b29f7b4d0027d7419baa)  
Reported by: [arcanum-ce.combat](https://github.com/zsogg/arcanum-ce.combat)  

You were supposed to be able to obtain location of Qintarra from him if you a female elf with Beauty 14, Charisma 10 and a reaction of 60.  
Beauty check is supposed to be done via script, but erroneously was done in the dialogue, and as a result the option never appeared in-game at all.

### [Madam Lil won't give Mr.Franklin quest if Beauty check was not passed on the first interaction](https://github.com/Dergash/arcanum-uap-hotfixes/issues/63)
Commits: [9264871](https://github.com/Dergash/arcanum-uap-hotfixes/commit/926487197d0f0f4eb0dc81069ea8878040cbf532)  

You needed to have Beauty of 6 first time you talk with Madam Lil, otherwise she won't give Mr. Franklin "quest" to you due to a bug in her script.  
Now script correctly checks for your current Beauty.

### [Blackroot Mayor has inaccessible floating dialogue for dumb characters](https://github.com/Dergash/arcanum-uap-hotfixes/issues/67)
Commits: [75a9245](https://github.com/Dergash/arcanum-uap-hotfixes/commit/75a9245d646fe0c1b0628219216704f11a7baa5b)  

When dumb PC picks an option `I take taxz.`, they were supposed to receive a floating line response `Yes, I am sure you will. Move along, imbecile.`  
Unfortunately the trigger for that was put into wrong field so dialog was silenty exited.  

Now you can see the inaccessible line in all its glory.

### [Dragon Cologne should add "elven perfume" effect (BE +1)](https://github.com/Dergash/arcanum-uap-hotfixes/issues/43)
Commits: [10aa7fd](https://github.com/Dergash/arcanum-uap-hotfixes/commit/10aa7fde3dae51a15ac33d667163cc8f9c0f8f0d)  

Now it correctly adds a temporary Beauty +1 bonus when you use it.  
Take note that it doesn't stack with itself or with identical bonus from Morning Star Perfume, and if you use both or the same perfumece twice bonus is removed for the duration of the effect.  
That is how existing vanilla game effect works, which I think pretty realistic.  

### [Surly Virgil has inaccessible dialogue about meeting Nasrudin at the Ring of Brodgar](https://github.com/Dergash/arcanum-uap-hotfixes/issues/49)
Commits: [92c31be](https://github.com/Dergash/arcanum-uap-hotfixes/commit/92c31be4c126c1b4cf43ab117f5a4a9b034823c4)  
Reported and fixed by: [arcanum-ce.combat](https://github.com/zsogg/arcanum-ce.combat)   

There was a typo in Surly Virgil line causing the line to check for non-existing story state, making the dialogue inacessible.

## Optional fixes

### [Filament Sword should be classified as cursed item](https://github.com/Dergash/arcanum-uap-hotfixes/issues/48)
Commits: [9d9f546](https://github.com/Dergash/arcanum-uap-hotfixes/commit/9d9f546f51e72982d81b7b687795bc2d880e4e8a)  
Reported by: [SCARaw](https://www.reddit.com/user/SCARaw/)  

Filament Sword has a nasty +20 critical fail penalty and can be considered Hexed item in terms of how it shows in UI.  
It's kinda subjective (number of other items also have penalties but aren't marked as hexed) which is why it didn't made it into main part of the hotfixes.  

### [Restore Potion of Paralysis on Half Ogre Island](https://github.com/Dergash/arcanum-uap-hotfixes/issues/16)
Commits: [611c9a8](https://github.com/Dergash/arcanum-uap-hotfixes/commit/611c9a8be604fc79c7387586c0648712be548f5e)  
Reported by: [SCARaw](https://www.reddit.com/user/SCARaw/)  

It is present in vanilla game, but UAP removes it with the following note:

> Removed the Potion of Paralysis schematic, since it's redundant.

Implied redundancy is that there is already a learned schematic in Chemistry Discipline 6 (Paralyzer).

I don't consider it a good enough argument to remove the schematic from the game:
- there is a clear lore value for why that schematic is there
- there is a clear gameplay value in not having to invest that deep into Chemistry Discipline for this particular item when developers provided a legitimate alternative 

Still, it was Drog's vision at the time, which is why the fix didn't made it into main part of the hotfixes.

# Version 1.1.0

## [Roseborough/Ring of Brodgar dialogue is inaccessible for Virgil and Z'an Al'urin](https://github.com/Dergash/arcanum-uap-hotfixes/issues/5)
Commits: [f7d968d](https://github.com/Dergash/arcanum-uap-hotfixes/commit/f7d968d383f4a34a84bc9491c580ad06176bc294)  

Both Virgil and Z'an Al'uring have voiced travelogue about Ring of Brodgar.  
At certain point during development the Ring of Brodgar was located in the area of Ancient Ruins (1755W 1480S).  
Final game has the Ring of Brodgar made part of Roseborough, but the dialogue condition was never amended to reflect that change.
Combined with `ia` engine bug, it made those dialogues are inaccessible.

Now you can ask Virgil and Z'an Al'urin about current location when in Roseborough to hear this restored dialogue.

## [Torian Kel has inaccessible dialogue for Hardin's Pass](https://github.com/Dergash/arcanum-uap-hotfixes/issues/6)
Commits: [93c98d9](https://github.com/Dergash/arcanum-uap-hotfixes/commit/93c98d9a352251545a3e5e70aeffd5bc9a2a43aa)  

Torian Kel's voiced travelogue for Hardin's Pass was previously inaccessible because landing point in `mes/gamearea.mes` was a tiny bit outside of the Hardin's Pass town map.  

I've moved the landing point a bit to restore his dialogue there.  

## [Murgo has inaccessible dialogue for Torin Quarry](https://github.com/Dergash/arcanum-uap-hotfixes/issues/8)
Commits: [ad0b585](https://github.com/Dergash/arcanum-uap-hotfixes/commit/ad0b585c41d2bbc084eaa29b650ce5e89d72b480)  

The travelogue for Murgo was inaccessible because Torin Quarry has lacked a Town Map. Apparently it was planned at some point, as the list of Town Maps in vanilla game does include the record for Torin Quarry. 

I've generated one (a small one, two sectors) to restore his dialogue.

## [Magnus offensive introduction makes him permanently unavailable as a companion](https://github.com/Dergash/arcanum-uap-hotfixes/issues/4)
Commits: [c7ff030](https://github.com/Dergash/arcanum-uap-hotfixes/commit/c7ff030c4a6cd885406dfb0e69260d56d9265abd)  

If Magnus reaction is low during introduction dialogue and you use polite branch, but you exit before asking his name, he is permanently lost as a companion - talking with him again only leads to Exit option.

Raising reaction afterwards (i.e. via Beauty increase) doesn't help.

This was happening because of two things:
- couple of exit dialogue options were lacking condition `me 1` checks
- another exit option was not seeting local variable that would allow to resume conversation later

Now conversation should no longer lead to dead end.

## [Dumb characters can't get Spot Traps expert training with Vegards MoltenFlow](https://github.com/Dergash/arcanum-uap-hotfixes/issues/12)
Commits: [a6043ab](https://github.com/Dergash/arcanum-uap-hotfixes/commit/a6043ab97671f0fd2761ea4bb552d52e6fe8ab6f)  

A `$` symbol was missing from the payment line, now he trains dumb characters successfully.

Thanks [@barbarbrick](https://www.flickr.com/people/163554572@N05/)!

## [Great Helm erroneously gives AC:18 instead of stated AC:3 DR:7](https://github.com/Dergash/arcanum-uap-hotfixes/issues/9)
Commits: [9356e8e](https://github.com/Dergash/arcanum-uap-hotfixes/commit/9356e8e3fcf69b9e431ea7d5d98499cd890292f4)  

When deciding between the wrong description and the wrong item parameters, I've decided that the fault lies with actual parameters, AC:18 has to be wrong.

It seems the intended progression of helms in vanilla game was:
- Helmet (ac:2 dr:5 PE:-1)
- Great Helm (ac:3 dr:7 PE:-1)
- Helm of Vision (ac:3 dr:7, crafted from Great Helm)
- Goggled Helmet (ac:6 dr:9 PE:+3, crafted from Helm of Vision)
  - or Miner's Helmet (ac: 15, light bonus, crafted from Helm of Vision)

But as it was, Great Helm was much more useful than Helm of Vision for all characters and a little bit more useful that Miner's Helmet for melee experts.

I've changed Great Helm prototype to provide AC:3 DR:7 as per item description.

## [Morning Star Perfume doesn't work](https://github.com/Dergash/arcanum-uap-hotfixes/issues/10)
Commits: [00cc4cf](https://github.com/Dergash/arcanum-uap-hotfixes/commit/00cc4cfb99328349a2275e10ed5014ea74bf8603)  

It seems that this item which is purchased from Tailors was supposed to provide you with a temporary +1 bonus to Beauty, but the item prototype was missing a necessary spell.

Now it should be usable.

## [Sarah Toon offensive dialogue erroneously shows retrieved deed option](https://github.com/Dergash/arcanum-uap-hotfixes/issues/3)
Commits: [2f21291](https://github.com/Dergash/arcanum-uap-hotfixes/commit/2f2129193bd708bb23a91b63190d5f28780cb8f8)  

If you initailly has a negative reaction with Sarah Toon, an option to tell you that you gave the deed to the mines to her brother will erroneously appear, even if you haven't done so.

I've added missing conditions to prevent that from happening.

# Version 1.0.0

## Magnus dialogue on Isle of Despair
Commits: [f129e79](https://github.com/Dergash/arcanum-uap-hotfixes/commit/f129e798a7d6af28a7afa74369fd84900dc8ead3)  

Magnus has two fully voiced dialogues about Isle of Despair, but only the second one is accessible, and only when you already have arrived there.
This dialogue implies that you already asked him about it, and indeed there was supposed to be another dialogue where you can ask him about the Island.

I've enabled this missing dialogue for Story State 5, so now you should be able to ask Magnus about Isle of Despair after receiving the quest to reach it from Gilbert Bates but before actually travelling there

## Magnus dialogue on search for Qintarra
Commits: [44c5894](https://github.com/Dergash/arcanum-uap-hotfixes/commit/44c5894fc940a12cefef1051af79a1b596d31203)  

As with Isle of Despair, Magnus has two dialogues on Qintarra, one is accessible when you already found it and another when you are searching for it.

I've enabled this missing dialogue for Story State 8, so now you should be able to ask Mask if he knows the location of Qintarra after speaking with Loghaire.

Note: This one can be considered a "mod" as while the response from Magnus is fully voiced, there is no player line for it in the original game so I had to come up with my own.

## Magnus dialogue about the Wheel Clan
Commits: [048c365](https://github.com/Dergash/arcanum-uap-hotfixes/commit/048c36543f91af3e723a0edffec1df5ff63805c5)  

Again, there are two fully voiced dialogues from Magnus about the Wheel Clan, but only one is accessible when you already found its location.

I've enabled this missing dialogue for Story State 7, so now you should be able to ask Magnus about it after speaking with Thorvald Two Stones.

Note: This one can be considered a "mod" as while the response from Magnus is fully voiced, there is no player line for it in the original game so I had to come up with my own.

## [Broken dialogue about Isle of Despair for Virgil, Vollinger, Sogg, Geoffrey and Tollo](https://github.com/Dergash/arcanum-uap-hotfixes/issues/1)
Commits: [99888d0](https://github.com/Dergash/arcanum-uap-hotfixes/commit/99888d09c6ae3dda794a32b7dc36074a6c505e18)  

Due to what I believe to be an [engine bug](https://github.com/alexbatalov/arcanum-ce/issues/167) in how `ia` condition checks are performed by the game engine, dialogues where you can ask your followers about Isle of Despair are unavailable in the game.

Followers affected:
- Virgil (voiced)
- Vollinger
- Sogg
- Geoffrey (voiced)
- Tollo

They all have a dialogue about Isle of Despair, but it does not work because `ia` which checks against id in `gamearea.mes` implicitly also requires that coordinates in this file also should have a Town Map. If there is no Town Map, the check fails.

Isle of Despair does have a town map, but the landing point as defined in `gamearea.mes` are slightly outside of the Town Maps, hence why all those dialogues weren't working.

To enable broken dialogues, I've adjusted coordinates slightly in `gamearea.mes`, moving the landing point from the ship closer to the camp gates, inside the Town Map.

Note: This one can be considered a "mod" as you land closer to the camp than in Vanilla, though the initial landing is still next to the ship as it handled by ship captain `.scr` file and not by `gamearea.mes`.
