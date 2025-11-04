fn main() {
    #[derive(Debug)]
    struct MyStruct(usize);
    let mut x = MyStruct(1);
    let mut cl = move |y: usize| {
        let MyStruct(xv) = x;
        let z = xv + y;
        println!("{}", z);
        // drop(x);
        x = MyStruct(z);
    };
    let _cla: &dyn FnOnce(usize) = &cl;
    // println!("{:?}", x);
    cl(1);
    cl(2);
}
