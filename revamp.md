# VOLINIT REVAMP

## I. Description 

The volinit animation is going to be completelh revamped into an admin panel for the terminal. With Categories that lead to specific directories or to sub categories that will run specific apps. It will begin with a short animation that gives the impression of loading, buffering, building, generating either a bar or short loop that is clean, sharp, and seamless. 

## II. Style

The entire graphical style from opening animated loop to the panels and menus will be neo-futurist monochrome black and white with brutalist elements. It will all look like the interface of some sci-fi computer system that was futuristic 20 years ago, so that 80s neo-futurist and brutalist design space. Animated wireframe geometric shapes, with old school crt style typography, and the admin panels should be clickable, selectable, and highlighted when selected, with the main panels moving to uncover the submenus. 

Some websites that capture the overall style, animation, and visuals that are expected from the revamp of volinit:
1. https://rebirthfromtheashes.com - animations, typography, brutalist aesthetic, only thing missing is the panel ui
2. https://basement.studio - wireframe geometric shapes
3. https://www.priceadapter.com - overall brutalist aesthetic
4. https://antimetal.com - monochromatic animations

Graphics that translate the design into visual concepts:
1. https://www.pinterest.com/pin/794040978072385605/ - wireframe geometric shapes
2. https://www.pinterest.com/pin/787426316106151095/ - admin panel HUD
3. https://www.pinterest.com/pin/444660163241883801/ - more wireframe geometric shapes
4. https://www.pinterest.com/pin/4604156681677947200/ - admin panel categories and submenus
5. https://www.pinterest.com/pin/724305552606951064/ - admin panel and submenus


## III. Panel & sub-menus 

The panel will be made up of the following categories:

* NETWORK - will lead to the Panhandler (~/Code/lowcache-git/thePanhandler) and open the make menu
* SYSTEM - will lead to a submenu
  * submenu: S.M.A.R.T. tests, System D status (success/fails), and a system monitor
* CODE - will open a submenu
  * submenu: first an input prompt for a repo (must be a directory somewhere in ~/Code/) if input does not match a dir then loops until a correct directory is chosen, then it cd to that directory and opens a lazygit display of the repo, and GIT will open another submenu
    * submenu: skill search opens a input prompt to plug in a search query into gh skills search <query> -L 100 and show results, ssh-add a particular id so  
* AI - will lead to a submenu
  * submenu: Claude, Muse, Codex, OpenCode, antigravity, nodecode, mako, ollama opens list of pulled models -> link to open webui
* POWER - will lead to a submenu 
  * submenu: Reboot, Shutdown, Logout
* NIX - will lead to a submenu
  * submenu: the nix-config directory (~/.nix-config) and open the make menu, search nixpkgs, run an app with nix-shell -p
* TERM - will exit the panel and give access to the shell with a open prompt

All the Categories minus TERM, will have an exit at every step of the way to cancel the current menu system and exit to the shell.

### Submenu

Each submenu will be revealed through the manipulation of the category panels with the same decorations that match the rest of the UI, if animated manipulation of the category panels is impossible then the submenu can be revealed through the main panel dissolving into the submenu with the same decorations as the rest of the interface. The user input will be a small modal with similar decorations that opens in the center of the screen on top of everything else. 

## IV. Flowchart

The flowchart show the short animation either being skipped or looping seamless until keystroke which would dissolve into the admin panel categories which when selected either go straight to the final endpoint, open a submenu with either a user input leading to an endpoint or the selection of an endpoint

|-----------------|         ||------------||   -----> endpoint 
||short animation|| -loop-> || Categories || --| 
|-----------------| -skip-> ||------------||   -----> submenu ---> input prompt ---> endpoint
                                                              |
                                                              ---> endpoint

## V. Technical

Given the terminal is limited in its ability to perform some of the more sophisticated animations and decorations than say a website, the point is to make the aesthetic as close as possible to the references. Given the parameters outlined in this document before now, the programming language would most certainly need to be Rust, however, I am open to suggestion, and results win the day, so whatever can create the visuals and menu/submenu sysstem is the winner. Actual graphics can be substituted for text based ascii graphics and typography as long as it lends the same neo-futurist design and brutalist aesthetic, and the functionalitu is consistent with what was outlined in this document.

## VI. Final

If anything is unclear, or substitutions and compromises need to be made, a short interview and brainstorm session can get you everything you need. Delegate with /tether and use whatever tools and skills are at your disposal in order to have the final output match this document 
