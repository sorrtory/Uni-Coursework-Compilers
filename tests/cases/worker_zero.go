package main

func divide(in chan int, out chan int) {
	out <- 84 / <-in
}

func zero(out chan int) {
	out <- 0
}

func main() {
	in := make(chan int)
	out := make(chan int)
	go divide(in, out)
	go zero(in)
	println(<-out)
}
