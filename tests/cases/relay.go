package main

func feed(in chan int) {
	in <- 7
	in <- 3
	in <- 99
}

func relay(out chan int) {
	in := make(chan int)
	go feed(in)
	out <- 100 + <-in*10 - <-in
	out <- <-in
}

func main() {
	out := make(chan int)
	go relay(out)
	println(1000 - <-out)
	println(<-out)
}
