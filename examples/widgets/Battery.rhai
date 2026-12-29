// Máy bàn không có pin trả về -1.
if battery < 0 {
    "Dùng nguồn điện"
} else if charging {
    "Đang sạc " + str(battery) + "%"
} else {
    "Pin " + str(battery) + "%"
}
