Creation log:


First commit - Adding the main.rs consisting of a listener-Port connection.
Default Port for this one - 9089

Verification after a quick native cargo run:- http://127.0.0.1:9089

Before and After:
<img width="205" height="75" alt="image" src="https://github.com/user-attachments/assets/69f942ab-4ef7-4d71-a73a-3d542e3fc77e" />

Second commit: Removed the first use line 
as we might need it when we get to finally show an html on screen


Third commit:
removed BufReader from {BufRead, BufReader} 
since both of them are inside of BufRead ,
how convenient.

extended the loop by including the let mut l function inside of it.

Finished it by giving a clean Code 200 to the client(my browser in this case.)


Before:

<img width="1755" height="1080" alt="image" src="https://github.com/user-attachments/assets/27d9beff-e030-493a-b9bf-90987d45d585" />

After:

<img width="1727" height="1080" alt="image" src="https://github.com/user-attachments/assets/73ada735-18e1-415f-8eea-81ddf73545ce" />



Fourth commit:

Dont get me wrong but its way more difficult to write a properly stylised github-viable instruction.md than it is to write some project in Rust.
And Im not using AI , so you can take my word on this one.


Acceptable encodings (at this point) - gzip, deflate, br, zstd.
Keep an eye on the cargo run terminal for key details as you connect.
<img width="1920" height="1080" alt="image" src="https://github.com/user-attachments/assets/404792e7-8e4c-47b0-a34f-49ef75d84f01" />

Just for the record , this is a container and not my actual machiine


Fifth commit:

Added html support , same stuff now we do Read straightup instead of Bufread.
For Buffer I made a mutable Buf performing 0u8 4096 times.
Why you may ask? Just to allocate 4KB of emptied spaces.
Now I can fill it with anything i want up until 4KB.

an index file can now be put directly on the src folder and it will work.

Plus , now , you can name the header , FINALLY,

Before And
      After<img width="466" height="239" alt="image" src="https://github.com/user-attachments/assets/73b9cee4-62dc-4b78-92d3-dd49567c71b2" />
     



