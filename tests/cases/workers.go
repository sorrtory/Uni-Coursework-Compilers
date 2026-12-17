package main

func first(jobs chan int, results chan int) {
	results <- 100 + <-jobs
}

func second(jobs chan int, results chan int) {
	results <- 200 + <-jobs
}

func dispatch(jobs chan int, done chan int) {
	jobs <- 17
	jobs <- 29
	done <- 1
}

func main() {
	jobs := make(chan int)
	results := make(chan int)
	done := make(chan int)
	go first(jobs, results)
	go second(jobs, results)
	go dispatch(jobs, done)
	println(<-done)
	println(<-results)
	println(<-results)
}
