**[How to install it](https://github.com/ericcurtin/falatide/blob/main/INSTALL.md)**, step by step for Android, iPhone, Windows, macOS and Linux.

**New in this version: a smoother start on phones.**

- The first pictures of the game are the slowest, because the graphics card sees everything for the first time. A phone now draws them without showing them, and the game appears when they come quickly one after the other. This wait ends 2.6 seconds after the start at the latest; on a Redmi 13 the first picture of 0.1.81 came after 2.8.
- The way to the loudspeaker is opened beside the game. In 0.1.79 this held a Redmi 13 up for almost half a second. What is played before it is open is heard from its beginning.
- Sounds, music and small pictures are made ready by threads of their own, so the shaders no longer wait behind them.
- On Android the system is asked at once to read the program from the storage.
- Who wants to compare can start the game with `--old-start`.

Not tested: this version has not been on a phone, in the emulator or in the iPhone simulator before its release, and whether every picture of the start now comes in time on a phone is not measured yet. On a Mac, in a window of a phone's size, the slow first pictures (33 to 61 milliseconds) all came before the first one that is shown, in 13 starts of 13. In six of them one or two pictures were late afterwards, and in five of 13 starts of 0.1.82 one to four; the reason is not known. Computers start as before. No voices are new.

New since 0.1.81: a sentence that you put together wrongly in the exam is seen as wrong; the tiles you win are set into the quay of the harbour; an exam or a test that you walk away from waits for you; the snail for slow voices stands only where a slow recording exists.

If you come from 0.1.76 or later, your downloaded voices stay until you get the new ones. If you go back to an older version, your progress stays, and an exam you have begun too.

New since 0.1.63: an A1 exam with 48 tasks that count and a badge for it, which is not an official certificate (what it rests on is in [docs/exam.md](https://github.com/ericcurtin/falatide/blob/main/docs/exam.md)); every stage wins one of 24 pieces of its place, for good, and the town lives; everybody speaks all four languages; a short and varied first round; grammar cards that come at the right moment, with every point marked; less memory, less work and an even picture on phones; progress is saved more safely.

Falatide is not finished. What you can play:

- a grey town that you win back, piece by piece
- eight places in 3D and eight exercises: catch the bottle, find it, serve at the counter, the odd one out, chats with several endings, a way of stones, letters, and saying it yourself
- the 700 words of the A1 course in English, European Portuguese, Brazilian Portuguese and Spanish, each from any of the others
- a test for every unit, and an exam with a badge at the end of the course
- settings, a plan page, and progress that is kept

**Voices.** In European Portuguese and English everybody speaks. The Android and iPhone apps carry the first 12 units of European Portuguese and the first three of the others; the rest is one download for each language, 8 to 17 MB, once, and the game asks before it. If you come from an older version and are further along, it asks you after the update, and your progress stays. In Brazilian Portuguese and Spanish everybody speaks too; slow recordings exist for only some of their lines. What has no recording is shown as text.

No native speaker has reviewed the course yet, and nobody has listened to all recordings. On a Redmi 13 the first round showed 56 pictures a second on average with version 0.1.81; 3 of 5,129 took longer than a thirtieth of a second, 122, 78 and 56 milliseconds, all in the first five seconds. The goal is none. Later versions have not been measured there yet. In Apple's iPhone simulator the first round plays; nobody has tried a real iPhone. The packages are not signed by Microsoft or Apple, so those systems warn you; the guide says what to press.

This release was made by itself from the newest change, after all its tests passed. `SHA256SUMS` lists the checksums of all files.
