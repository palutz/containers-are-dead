
# Components continued...

By defining an ```fn main()``` {} in our ```main.rs``` file and compiling to the ```wasm32-wasip2``` target we automatically implemented the **wasi:cli/run** interface declaring ourselves to provide the behaviour of **“a traditional CLI executable”**. You can see the test verifier for this workshop depending on this exact interface here. The **wasm32-wasip2** target conveniently took care of implementing this interface for us when we declared
