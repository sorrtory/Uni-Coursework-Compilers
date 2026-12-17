package main

func send(ch chan int) {
	ch <- 42
}

func main() {
	ch := make(chan int)
	go send(ch)
	println(<-ch)
}
