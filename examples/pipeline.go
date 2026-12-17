package main

func feed(out chan int) {
	out <- 11
	out <- 14
}

func adjust(in chan int, out chan int) {
	x := <-in
	out <- (x-10)*3/2 + 5
	y := <-in
	out <- (y-10)*3/2 + 5
}

func main() {
	in := make(chan int)
	out := make(chan int)
	go feed(in)
	go adjust(in, out)
	println(<-out)
	println(<-out)
}
