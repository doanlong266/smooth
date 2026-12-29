/*smooth-online
title = "CafeF"
hint = "Tìm mã hoặc tên công ty"
interval = 1
initial = { key = "HPG", title = "Công ty cổ phần Tập đoàn Hòa Phát", image = "HPG_20241111162735.jpg", market = 1 }
search = "https://apiweb.cafef.vn/cafefsearch/api/v1/searching/Companies/SearchByKeyWord?keyword={query}&pageIndex=1&pageSize=10"
results = "/value/documents"
key = "/document/symbol"
name = "/document/title"
image = "/document/avatarUrl"
images = "https://cafefnew.mediacdn.vn/LOGO/"
sources = [
  "https://cafef.vn/du-lieu/Ajax/PageNew/PriceRealTimeHeader.ashx?Symbol={id}",
  "https://cafef.vn/du-lieu/Ajax/PageNew/RealtimePrice.ashx?Symbol={id}"
]
value = "/0/Data/Gia"
base = "/0/Data/GiaThamChieu"
timestamp = "/0/Data/ThoiGian"
offset = 7
unit = "nghìn đồng"
price_fields = ["price", "ceiling", "floor", "price", "price", "price"]
fields = [
  ["Tham chiếu", "/0/Data/GiaThamChieu", 2],
  ["Giá trần", "/1/Data/GiaTran", 2],
  ["Giá sàn", "/1/Data/GiaSan", 2],
  ["Mở cửa", "/1/Data/GiaMoCua", 2],
  ["Cao nhất", "/1/Data/GiaCaoNhat", 2],
  ["Thấp nhất", "/1/Data/GiaThapNhat", 2],
  ["Khối lượng", "/0/Data/KhoiLuong", 0],
  ["NN mua", "/1/Data/KhoiLuongNNMua", 0],
  ["NN bán", "/1/Data/KhoiLuongNNBan", 0]
]

# Giờ Việt Nam, thứ Hai đến thứ Sáu. Mốc kết thúc không thuộc phiên.
[calendar]
search_market = "/document/centerId"
quote_market = "/0/Data/MaSan"
markets = [[1, "HOSE"], [2, "HNX"], [9, "UPCoM"]]
# HHMM bắt đầu, kết thúc, tên phiên nếu chưa biết sàn / HOSE / HNX / UPCoM.
periods = [
  [900, 915, ["Phiên sáng", "ATO", "Liên tục", "Liên tục"]],
  [915, 1130, ["Phiên sáng", "Liên tục", "Liên tục", "Liên tục"]],
  [1300, 1430, ["Phiên chiều", "Liên tục", "Liên tục", "Liên tục"]],
  [1430, 1445, ["Phiên chiều", "ATC", "ATC", "Liên tục"]],
  [1445, 1500, ["Cuối phiên", "Thỏa thuận", "PLO", "Liên tục"]]
]
# Các ngày nghỉ giao dịch trong tuần theo thông báo của Sở. Bổ sung khi lịch thay đổi.
holidays = [
  "2026-01-01", "2026-01-02", "2026-02-16", "2026-02-17", "2026-02-18", "2026-02-19", "2026-02-20",
  "2026-04-27", "2026-04-30", "2026-05-01", "2026-08-31", "2026-09-01", "2026-09-02",
  "2027-01-01", "2027-02-04", "2027-02-05", "2027-02-08", "2027-02-09", "2027-02-10",
  "2027-04-16", "2027-04-30", "2027-05-03", "2027-07-27", "2027-09-02", "2027-09-03", "2027-11-24"
]
*/
// Dòng này quyết định nội dung hiện trên thanh. Có thể thay percent bằng change.
symbol + "  " + value + "  " + percent
