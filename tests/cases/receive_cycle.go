package main

func exchange(in chan int, out chan int) {
	out <- <-in + 1
	out <- <-in + 1
}

func main() {
	request := make(chan int)
	reply := make(chan int)
	go exchange(request, reply)
	request <- 41
	println(<-reply)
	println(<-reply)
}
