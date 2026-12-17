package main

func send(out chan int) {
	out <- 42
	out <- 99
	println(100)
}

func main() {
	ch := make(chan int)
	go send(ch)
	println(<-ch)
}
