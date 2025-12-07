extern crate trpl;

fn main() {
    trpl::run(async {
        // move the owned String into an async block (here the outer trpl::run block)
        let s = String::from("hello");
        // clone if you need to keep the original too
        let s_owned = s.clone();

        // create an async block that takes ownership (move)
        let fut = async move {
            let r: String = s_owned; // r owns the string now
            trpl::sleep(std::time::Duration::from_secs(1)).await;
            println!("owned r across await = {}", r);
        };
        fut.await;
        // original s still exists (we cloned), you can use it
        println!("original s = {}", s);
    });
}
