package main

func exchange(in chan int, out chan int) {
	out <- 2
	println(<-in)
}

func main() {
	request := make(chan int)
	reply := make(chan int)
	go exchange(request, reply)
	request <- 1
	println(<-reply)
}
