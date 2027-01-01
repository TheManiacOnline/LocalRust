Pre-requisites:
1. A PC/server (Any-End)
2. rust/rustc(Note:
these are 2 different packages that might conflict with each other, so beware!
)
3. git
4. cargo

Procedure:
(*Assuming that all of us are on Linus/FreeBSD/UNIX-Likes*)
[*I USE ARCH BTW*]

### Development
```bash
mkdir -p server
cd server
cargo init
cd 
 // throws you back to the root directory , possibly your home directory //
git clone https://github.com/TheManiacOnline/LocalRust.git 
 // its like downloading but without needing an app //
mkdir -p server 
 // making a new directory called server //
cd server 
 // get inside the server //
cargo init 
 // initialise cargo to create a build structure asap //
ls
```

<img width="612" height="234" alt="image" src="https://github.com/user-attachments/assets/3b08bd7d-3ddb-4a47-8f80-57a35482a57d" />

```
cd
  //again , returns back to home//
mv ~/LocalRust/main.rs ~/server/src/main.rs
  // this copies the main file to the source of build file //
cargo run
  // Thats it , now open your browser and check out 127.0.0.1:9089 //
```
