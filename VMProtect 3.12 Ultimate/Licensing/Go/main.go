package main

import (
 "fmt"
 "vmprotect"
)

func main() {
	fmt.Printf("HWID = %v\n", vmprotect.GetCurrentHWID())

	fmt.Printf("SetSerialNumber = %v\n", vmprotect.SetSerialNumber(
		"DNFCuFxL919NSGmxt2izZOs2TGE8rXLcN7JgKz4cF37aktJxzNARAEqfeJ0XPWYeKQrurHP7TE/W"+
		"6KYx9ZK+/ZHu+723gQi9PYCTgZVkBnYw4KdNqKBpxtu28TjuXy5JflWPw0+y4giXTe1EbbX81+Ys"+
		"MBYlsr606kudMn3KgGy1thNkAtma2FUazV/xEjZrlm1KZ6ry5uBev2jSGceG4oVGawTO7QPBE8m6"+
		"sIsVVOrswgphbtZRc1ziuKdteQRLHrH7xArXKgulM7A2y3NXKAHwfiOREDj6sdxMhOq7NBtc5vST"+
		"jXusqkOc8rKzNdY2kxuFEdI9HnXCKc0UGKagLw=="));

	data := vmprotect.GetSerialNumberData();
	fmt.Printf("State = %v\n", data.State)
	fmt.Printf("UserName = %v\n", data.UserName)
	fmt.Printf("UserData = %v\n", data.UserData)
	fmt.Printf("Expire = %v\n", data.Expire)
}