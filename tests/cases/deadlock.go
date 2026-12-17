package main

func main() {
	ch := make(chan int)
	println(<-ch)
}
