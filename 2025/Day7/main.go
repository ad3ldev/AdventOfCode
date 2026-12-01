package main

import (
	"fmt"
	"os"
	"slices"
	"strings"
)

type Point struct {
	X int
	Y int
}

func splitAndRemoveEmpty(input string, splitter string) []string {
	processedInput := strings.Split(input, splitter)
	processedInput = slices.DeleteFunc(processedInput, func(s string) bool {
		return s == ""
	})
	return processedInput
}

func bfs(maze []string) {
	maxX := len(maze)
	maxY := len(maze[0])
	points := []Point{}
	visited := map[string]bool{}

	for i := range maze[0] {
		if maze[0][i] == 'S' {
			start := Point{X: 0, Y: i}
			points = append(points, start)
			key := fmt.Sprintf("%d,%d", start.X, start.Y)
			visited[key] = true
			break
		}
	}

	split := 0
	for len(points) > 0 {
		point := points[0]
		points = points[1:]
		for point.X < maxX {
			current := maze[point.X][point.Y]
			if current == '^' {
				split++
				left := point.Y - 1
				if left >= 0 {
					key := fmt.Sprintf("%d,%d", point.X, left)
					if !visited[key] {
						points = append(points, Point{X: point.X, Y: left})
						visited[key] = true
					}
				}
				right := point.Y + 1
				if right < maxY {
					key := fmt.Sprintf("%d,%d", point.X, right)
					if !visited[key] {
						points = append(points, Point{X: point.X, Y: right})
						visited[key] = true
					}
				}
				break
			}
			point.X += 1
			key := fmt.Sprintf("%d,%d", point.X, point.Y)
			if visited[key] {
				break
			}
			visited[key] = true
		}
	}
	fmt.Println("BFS (Part 1):", split)
}

func solve(maze []string) {
	bfs(maze)
}

func main() {
	file, _ := os.ReadFile("input.txt")
	rawInput := splitAndRemoveEmpty(string(file), "\n")
	solve(rawInput)
}
