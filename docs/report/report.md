---
title: "Kiểm thử API tự động với Bruno trên hệ thống LMS"
student-name: "Doãn Văn An"
student-id: "20252778M"
course-code: ""
lecturer: ""
place-year: "Hà Nội – 2026"
cover-logo: "assets/logo-hust.png"
---

::: {.markdown-only}

# Mục lục

- [Tóm tắt](#tóm-tắt)
- [Đóng góp chính](#đóng-góp-chính)
- [Từ khóa](#từ-khóa)
- [1. Tổng quan kiểm thử API](#1-tổng-quan-kiểm-thử-api)
  - [1.1. Bối cảnh ứng dụng trong LMS](#11-bối-cảnh-ứng-dụng-trong-lms)
  - [1.2. Nhu cầu kiểm thử có khả năng audit](#12-nhu-cầu-kiểm-thử-có-khả-năng-audit)
  - [1.3. Mục tiêu, phạm vi, phương pháp nghiên cứu](#13-mục-tiêu-phạm-vi-phương-pháp-nghiên-cứu)
- [2. Giải pháp Bruno & Workflow Git-friendly](#2-giải-pháp-bruno--workflow-git-friendly)
  - [2.1. So sánh Bruno với Postman, Insomnia](#21-so-sánh-bruno-với-postman-insomnia)
  - [2.2. Cấu trúc Bruno & Bru Markup](#22-cấu-trúc-bruno--bru-markup)
  - [2.3. Quản lý biến, scripting, assertions](#23-quản-lý-biến-scripting-assertions)
  - [2.4. Khả năng tự động hóa với CLI, Desktop](#24-khả-năng-tự-động-hóa-với-cli-desktop)
- [3. Thiết kế bộ kiểm thử API cho Andv-LMS](#3-thiết-kế-bộ-kiểm-thử-api-cho-andv-lms)
  - [3.1. Nguyên tắc thiết kế & mô hình dữ liệu](#31-nguyên-tắc-thiết-kế--mô-hình-dữ-liệu)
  - [3.2. Kiểm thử xác thực, phân quyền tài khoản](#32-kiểm-thử-xác-thực-phân-quyền-tài-khoản)
  - [3.3. Kiểm thử nghiệp vụ khóa học, tiến độ](#33-kiểm-thử-nghiệp-vụ-khóa-học-tiến-độ)
  - [3.4. Kiểm thử chức năng quản trị, hồ sơ](#34-kiểm-thử-chức-năng-quản-trị-hồ-sơ)
  - [3.5. Kiểm thử tích hợp Storage, Stripe Payment](#35-kiểm-thử-tích-hợp-storage-stripe-payment)
  - [3.6. Kiểm thử trường hợp biên, độ bao phủ API](#36-kiểm-thử-trường-hợp-biên-độ-bao-phủ-api)
- [4. Thực nghiệm & Đánh giá](#4-thực-nghiệm--đánh-giá)
  - [4.1. Quy trình thực thi kiểm thử tự động](#41-quy-trình-thực-thi-kiểm-thử-tự-động)
  - [4.2. Kết quả đạt được & giá trị ứng dụng](#42-kết-quả-đạt-được--giá-trị-ứng-dụng)
  - [4.3. Hạn chế, hướng phát triển](#43-hạn-chế-hướng-phát-triển)
- [5. Kết luận](#5-kết-luận)
- [Tài liệu tham khảo](#tài-liệu-tham-khảo)

# Danh mục bảng biểu

- [Bảng 1. Đặc điểm kỹ thuật của hệ thống thử nghiệm Andv-LMS](#bang-1)
- [Bảng 2. So sánh Bruno, Postman và Insomnia theo yêu cầu của đề tài](#bang-2)
- [Bảng 3. Tổ chức collection Bruno trong dự án Andv-LMS](#bang-3)
- [Bảng 4. Nhóm lệnh thực thi Bruno API test trong dự án](#bang-4)
- [Bảng 5. Đối chiếu nhóm route backend với phạm vi Bruno coverage](#bang-5)
- [Bảng 6. Kết quả thực thi thực nghiệm các bộ kiểm thử Bruno API](#bang-6)

# Danh mục hình vẽ

- [Hình 1. Giao diện trang chủ (Homepage) ứng dụng học tập trực tuyến Andv-LMS](#hinh-1)
- [Hình 2. Kiến trúc hệ thống Andv-LMS và vị trí bộ kiểm thử Bruno API](#hinh-2)
- [Hình 3. So sánh workflow kiểm thử giữa Bruno (Bru Markup) và Postman/Insomnia](#hinh-3)
- [Hình 4. Sơ đồ trình tự tích hợp Stripe Checkout, Webhook và mở khóa học phần](#hinh-4)
- [Hình 5. Lưu đồ quy trình thực thi kiểm thử tự động với Bruno CLI](#hinh-5)
- [Hình 6. Giao diện quản lý bộ sưu tập và kết quả thực thi kịch bản kiểm thử trên Bruno Desktop](#hinh-6)
- [Hình 7. Màn hình kết quả thực thi tự động toàn bộ bộ kiểm thử Bruno API qua CLI trong Terminal](#hinh-7)
- [Hình 8. Đồ thị phân bố độ bao phủ kiểm thử API theo nhóm route backend](#hinh-8)

:::

::: {.report-cover}
:::

::: {.word-contents}
:::

# Tóm tắt

Báo cáo nghiên cứu giải pháp kiểm thử API tự động theo Git-friendly workflow với Bruno và thử nghiệm trên hệ thống Andv-LMS. Bruno lưu request bằng file văn bản trong repository, hỗ trợ review qua Git, chạy bằng CLI và thao tác tương tác bằng Desktop. Bộ kiểm thử bao phủ xác thực, phân quyền, khóa học, ghi danh, tiến độ, quản trị, hồ sơ, storage, payment, webhook và edge cases. Báo cáo đánh giá thực thi CLI/Desktop, route coverage và các hướng mở rộng CI/CD, reporting, fuzzing và performance testing.

# Đóng góp chính

Đóng góp chính là mô tả Bruno như một artifact mã nguồn có thể review, tái chạy và audit; thiết kế collection theo workflow Andv-LMS; và đối chiếu nhóm route backend với request Bruno để đánh giá coverage. Assertions, scripts, biến môi trường, seed dữ liệu và helper routes được trình bày trong phạm vi kiểm thử có kiểm soát.

# Từ khóa

Kiểm thử API; Bruno; Git-friendly workflow; kiểm thử tự động; LMS; Fastify; Better Auth; Stripe webhook.

# 1. Tổng quan kiểm thử API

## 1.1. Bối cảnh ứng dụng trong LMS

Trong hệ thống web nhiều tầng, API là hợp đồng giữa giao diện, business logic, cơ sở dữ liệu và dịch vụ ngoài. Với LMS, một request có thể thay đổi trạng thái học tập, quyền truy cập, thanh toán hoặc dữ liệu cá nhân; vì vậy kiểm thử phải xác minh cả dữ liệu và quyền thực hiện hành động. Kiểm thử API nằm giữa unit/integration test và browser-level test trong test pyramid: đủ gần business logic để phát hiện lỗi nghiệp vụ nhưng ít phụ thuộc rendering và trình duyệt [1]. Ở Andv-LMS, API xử lý course public, session, quyền admin, presigned upload, Stripe Checkout và webhook, tạo thành các hợp đồng liên kết Next.js, Fastify, PostgreSQL, Better Auth, Stripe và storage S3-compatible [2-6]. Thay đổi không được kiểm thử có thể làm hỏng truy cập bài học, quản trị course, enrollment sau thanh toán hoặc upload media.

Các rủi ro này có tính liên đới: lỗi session ảnh hưởng protected route, lỗi schema ảnh hưởng nhiều màn hình, còn webhook có thể trả 2xx nhưng không cấp quyền học. Vì vậy collection được tổ chức theo workflow có trạng thái, trong đó session phải truy cập được route protected, hoàn thành lesson phải thay đổi progress và webhook phải mở khóa enrollment; cách này có giá trị hơn việc chỉ liệt kê endpoint.

Giao diện trang chủ (Homepage) của hệ thống học tập Andv-LMS được thể hiện chi tiết trong [Hình 1]. Màn hình thể hiện bố cục thiết kế hiện đại, danh mục khóa học nổi bật và các thành phần tương tác chính mà học viên tiếp xúc trước khi thực hiện các yêu cầu API bên dưới.

<a id="hinh-1"></a>

![Hình 1. Giao diện trang chủ (Homepage) ứng dụng học tập trực tuyến Andv-LMS](images/hinh-homepage.png){width=6.0in}

Sơ đồ kiến trúc tổng quan hệ thống Andv-LMS cùng vị trí tác động và ranh giới bảo vệ của bộ kiểm thử Bruno API được thể hiện trong [Hình 2]. Sơ đồ minh họa mối liên kết giữa tầng giao diện Next.js, tầng xử lý backend Fastify, cơ sở dữ liệu PostgreSQL, engine xác thực Better Auth, các dịch vụ bên ngoài và các phương thức thực thi Bruno CLI cũng như Bruno Desktop. Các thông số đặc điểm kỹ thuật chính của hệ thống thử nghiệm Andv-LMS được tổng hợp trong [Bảng 1].

<a id="hinh-2"></a>

![Hình 2. Kiến trúc hệ thống Andv-LMS và vị trí bộ kiểm thử Bruno API](images/hinh-1-kientruc-andv-lms.png){width=6.0in}

<a id="bang-1"></a>

Table: Bảng 1. Đặc điểm kỹ thuật của hệ thống thử nghiệm Andv-LMS

Thành phần | Công nghệ sử dụng | Vai trò trong hệ thống | Ý nghĩa đối với kiểm thử API
--- | --- | --- | ---
Frontend | Next.js, React, TypeScript | Cung cấp trang khóa học công khai, khu vực học tập, thanh toán, hồ sơ và quản trị | API test bảo vệ hợp đồng dữ liệu mà frontend sử dụng
Backend | Fastify, TypeScript | Cung cấp REST API, OpenAPI document, xử lý xác thực, nghiệp vụ khóa học, storage và webhook | Là đối tượng kiểm thử chính của Bruno collection
Dữ liệu | PostgreSQL, Drizzle ORM | Lưu user, profile, course, chapter, lesson, enrollment và lesson progress | Kiểm thử cần xác minh trạng thái dữ liệu trước và sau workflow
Xác thực | Better Auth | Quản lý đăng nhập, đăng ký, session, đăng xuất và reset mật khẩu | Bruno cần kiểm tra session hợp lệ, session thiếu và lifecycle tài khoản
Bảo vệ API | Arcjet | Bổ sung lớp bảo vệ request, bot detection và rate limiting ở auth adapter | Kiểm thử xác thực cần chạy trong môi trường cấu hình kiểm soát
Thanh toán | Stripe | Tạo checkout session và xử lý sự kiện webhook | Bruno cần kiểm tra checkout, webhook chữ ký hợp lệ và mở khóa enrollment
Lưu trữ media | S3 hoặc R2 tương thích S3 | Cấp presigned URL, upload cover, thumbnail và video | Bruno kiểm thử end-to-end từ API cấp URL tới upload và xóa file
API automation | Bruno CLI, Bruno Desktop, Bru Markup | Lưu collection bằng file, chạy request, scripts, assertions và biến môi trường | Là giải pháp kiểm thử API chính được nghiên cứu trong báo cáo

## 1.2. Nhu cầu kiểm thử có khả năng audit

Các công cụ truyền thống như Postman và Insomnia từng phổ biến nhưng tạo ma sát về cloud, privacy và source control. Việc Postman bỏ Scratchpad và Insomnia yêu cầu đăng nhập/sync cloud làm tăng rủi ro khi collection chứa token, dữ liệu thử nghiệm hoặc thông tin cá nhân [10, 11]. Collection JSON nguyên khối cũng khó diff và dễ xung đột khi nhiều nhánh cùng sửa. Vì vậy, dự án cần artifact file-based có thể lưu cục bộ, review và truy vết bằng Git.

## 1.3. Mục tiêu, phạm vi, phương pháp nghiên cứu

Mục tiêu là nghiên cứu Bruno theo Git-friendly workflow và áp dụng trên Andv-LMS; phân tích Bru Markup, assertions, scripting, variables, CLI/Desktop; thiết kế collection theo workflow; và đánh giá coverage, review, audit và automation. Phạm vi gồm REST API và workflow HTTP: system, auth, protected course, admin, profile, storage, payment, webhook, desktop helpers và edge cases; UI, load, security chuyên sâu, social OAuth browser flow và provider-level test nằm ngoài thực nghiệm. Phương pháp thực hiện gồm nghiên cứu Bruno và công cụ liên quan [7-9], phân tích route, dữ liệu, scripts và fixtures, thiết kế request theo workflow, chạy CLI/Desktop và đánh giá coverage, auth boundary, tích hợp ngoài và khả năng duy trì Git.

# 2. Giải pháp Bruno & Workflow Git-friendly

## 2.1. So sánh Bruno với Postman, Insomnia

Bruno được lựa chọn vì giải quyết đồng thời ba yêu cầu cốt lõi của đề tài: collection có thể quản lý trực tiếp bằng Git, dữ liệu được giữ ngoại tuyến và cùng một tập request có thể sử dụng cho cả kiểm thử tương tác lẫn tự động hóa. Trong khi Postman và Insomnia thường dựa vào workspace nền tảng hoặc collection JSON có cấu trúc lớn, khó đọc diff và dễ tạo xung đột khi nhiều nhánh cùng chỉnh sửa [10], Bruno lưu từng request bằng Bru Markup trong filesystem. URL, header, body, script và assertion vì vậy tạo thành những thay đổi nhỏ, có thể review cùng source code. Mô hình MIT/open-source, offline-first, không yêu cầu tài khoản cloud và dùng chung collection giữa Desktop với CLI cũng phù hợp trực tiếp với yêu cầu bảo mật, audit và khả năng tự chủ dữ liệu của Andv-LMS [11, 12].

Điểm nổi bật hơn cả là tốc độ phát triển người dùng của Bruno đang thể hiện xu hướng vượt trội rõ rệt so với Postman. Bruno tăng từ khoảng 200 người dùng hoạt động hằng tháng vào tháng 10/2023 lên 200.000 vào tháng 11/2024, tương đương 1.000 lần [13]; trong khi Postman tăng từ hơn 25 triệu người dùng năm 2023 lên hơn 35 triệu năm 2024, tương đương khoảng 1,4 lần hay 40% [14]. Hệ số tăng trưởng 1.000 lần so với 1,4 lần cho thấy Bruno không chỉ nhận được sự quan tâm nhất thời mà đang tạo ra một làn sóng chuyển dịch mạnh của cộng đồng phát triển API sang mô hình local-first, Git-friendly và không phụ thuộc cloud.

Các số liệu mới nhất tiếp tục củng cố xu hướng này trong năm 2025 và 2026. Theo tổng kết công bố tháng 1/2026, người dùng hoạt động hằng tháng của Bruno tăng từ khoảng 250.000 vào tháng 1/2025 lên hơn 600.000 vào tháng 12/2025, tức tăng 2,4 lần hay hơn 140% trong một năm; có tháng công cụ thu hút 250.000 người dùng mới, còn GitHub stars tăng từ 26.000 lên 40.000 [15]. Đến giữa năm 2026, repository Bruno đạt khoảng 44.900 stars và 2.600 forks [12], trong khi gói `@usebruno/cli` đạt khoảng 224.799 lượt tải mỗi tuần và phát hành phiên bản 4.0.0 vào tháng 8/2026 [16]. Cùng thời điểm, Postman công bố hơn 40 triệu người dùng [17], chỉ tăng khoảng 1,14 lần so với mốc 35 triệu năm 2024. Mặc dù Bruno và Postman công bố các chỉ số usage theo cách khác nhau, chuỗi dữ liệu 2023–2026 vẫn cho thấy cùng một kết luận rõ ràng: Bruno duy trì tốc độ tăng trưởng tương đối vượt trội, tiếp tục mở rộng nhanh trong khi Postman đã bước vào giai đoạn tăng trưởng chậm hơn của một nền tảng trưởng thành. Vì vậy, Bruno được lựa chọn không chỉ nhờ ưu thế kỹ thuật mà còn nhờ sức tăng trưởng hiện tại và triển vọng hệ sinh thái trong những năm tiếp theo.

Sơ đồ so sánh workflow quản lý bộ kiểm thử giữa mô hình truyền thống (Postman, Insomnia) và mô hình Git-friendly của Bruno được minh họa chi tiết trong [Hình 3]. Sơ đồ làm rõ sự khác biệt giữa việc duy trì một tệp JSON nguyên khối gây xung đột mã nguồn và việc quản lý các tệp `.bru` độc lập có thể review dễ dàng trên hệ thống quản lý phiên bản Git. Bảng tổng hợp so sánh đặc điểm kỹ thuật và đáp ứng yêu cầu giữa ba công cụ được thể hiện trong [Bảng 2].

<a id="hinh-3"></a>

![Hình 3. So sánh workflow kiểm thử giữa Bruno (Bru Markup) và Postman/Insomnia](images/hinh-2-sosanh-bruno-postman.png){width=6.0in}

<a id="bang-2"></a>

Table: Bảng 2. So sánh Bruno, Postman và Insomnia theo yêu cầu của đề tài

Tiêu chí | Bruno | Postman | Insomnia | Nhận xét đối với đề tài
--- | --- | --- | --- | ---
Quản lý bằng Git | Lưu request thành file .bru trong thư mục collection | Có thể export collection hoặc dùng cơ chế nền tảng, nhưng diff collection lớn thường khó đọc | Có hỗ trợ đồng bộ và quản lý collection, tùy cách cấu hình | Bruno phù hợp khi repository là nguồn kiểm thử chính
Độ rõ của diff | Request nhỏ, tách theo file và thư mục nghiệp vụ | Collection xuất ra thường có cấu trúc JSON lớn | Có thể rõ hơn khi tổ chức tốt, nhưng vẫn phụ thuộc workflow | Bruno thuận lợi cho review thay đổi test trong pull request
Lưu trữ ngoại tuyến | Hoàn toàn ngoại tuyến, lưu trữ cục bộ trên thư mục dự án | Hạn chế chạy ngoại tuyến sau khi loại bỏ tính năng Scratchpad | Bắt buộc tài khoản và kết nối đám mây từ phiên bản 8.0 | Bruno đảm bảo an toàn thông tin và khả năng tự chủ dữ liệu
Giấy phép và chi phí | Mã nguồn mở hoàn toàn với giấy phép MIT, miễn phí | Thương mại hóa, giới hạn tính năng làm việc nhóm ở bản miễn phí | Thương mại hóa dần, hạn chế tính năng cộng tác ngoại tuyến | Bruno giúp tối ưu chi phí và tránh rủi ro phụ thuộc nhà cung cấp
CLI automation | Có Bruno CLI và lệnh bru run | Có Newman hoặc Postman CLI tùy mô hình sử dụng | Có CLI tùy phiên bản và cấu hình | Cả ba đều có hướng automation, Bruno nổi bật ở nguồn file Git-friendly
Desktop-assisted execution | Có Bruno Desktop dùng cùng collection | Có Postman Desktop và cloud workspace | Có Insomnia Desktop | Bruno Desktop bổ trợ cho cùng artifact test trong repo
Audit workflow | Dễ truy vết từng request, script và assertion qua Git | Phụ thuộc cách xuất collection và quản lý workspace | Phụ thuộc cách đồng bộ và lưu collection | Bruno phù hợp với yêu cầu audit-friendly của đề tài
Phù hợp với Andv-LMS | Cao vì collection nằm trong bruno/ và script npm gọi trực tiếp CLI | Có thể dùng nhưng cần duy trì collection theo cách khác | Có thể dùng nhưng cần thiết kế lại workflow | Đề tài chọn Bruno để giảm ma sát giữa API test và source control

## 2.2. Cấu trúc Bruno & Bru Markup

Bruno là công cụ kiểm thử và làm việc với API được thiết kế theo hướng lưu collection trên hệ thống file. Thay vì coi collection là dữ liệu chỉ tồn tại trong ứng dụng, Bruno lưu request bằng định dạng Bru Markup, cho phép request, headers, body, scripts, assertions và metadata được biểu diễn trong các file văn bản. Đặc điểm này phù hợp với workflow Git-friendly vì thay đổi có thể được xem bằng diff, review trong pull request và quản lý cùng mã nguồn ứng dụng [7]. Trong một file `.bru`, phần `meta` định danh request và thứ tự chạy; method như `get`, `post`, `put` hoặc `delete` mô tả URL và kiểu body; `headers` mô tả metadata HTTP; `body` mô tả JSON hoặc file upload; `script:pre-request` chuẩn bị dữ liệu động; và `tests` chứa assertions sau response. Với cách tổ chức này, request và kỳ vọng kiểm thử nằm trong cùng một artifact thay vì tách rời giữa công cụ và tài liệu.

Trong Andv-LMS, collection được tổ chức theo các thư mục nghiệp vụ như system/auth, protected/admin routes, user/course/admin workflows, storage, payment, auth lifecycle, edge và desktop helpers. Mỗi thư mục có một mục tiêu và điều kiện chạy rõ ràng: smoke/contract chỉ cần backend, các workflow cần seed, storage cần S3-compatible provider, payment cần Stripe test mode và auth lifecycle cần OTP runtime. Từng request vẫn đủ nhỏ để review trong khi toàn bộ collection bao phủ được workflow nhiều bước.

## 2.3. Quản lý biến, scripting, assertions

Assertions chuyển request từ thao tác gửi thử thành kiểm thử có tiêu chí, bao gồm status code, kiểu dữ liệu, role, trạng thái `success`, giá trị `enrolled`, dữ liệu course/lesson và thông báo lỗi. Scripting xử lý workflow có trạng thái bằng runtime variable, header động hoặc payload đã ký; chẳng hạn payment workflow lấy payload và signature ở runtime, gắn `stripe-signature` rồi gửi raw body tới backend để xác minh đúng webhook secret [5].

Biến môi trường tách URL, tài khoản seed, ID course/lesson, thông tin payment và token helper khỏi nội dung request, giúp cùng collection chạy ở local hoặc staging mà không gắn cứng cấu hình và secret. Runtime variables tiếp tục truyền dữ liệu sinh trong lúc chạy, như `uploadUrl`, storage `key` hoặc course vừa tạo, sang các bước upload, cập nhật, reorder và cleanup. Nhờ vậy workflow nhiều bước vẫn được tự động hóa mà từng request vẫn độc lập và dễ review.

## 2.4. Khả năng tự động hóa với CLI, Desktop

Desktop phục vụ chạy tương tác và điều tra lỗi, còn CLI phục vụ terminal, npm scripts và CI/CD [7]; cả hai dùng cùng collection nên không tạo hai nguồn test. Andv-LMS chia các script thành smoke/contract cho pull request và full/payment/coverage cho staging có database, storage hoặc Stripe test env, qua đó làm rõ điều kiện tiền đề và giảm chi phí phản hồi.

Thứ tự chạy vẫn là một phần của thiết kế: seed đi trước request đọc, login đi trước route protected, presigned URL đi trước upload, checkout pending đi trước webhook và OTP được xuất sau request reset. Desktop helper hỗ trợ các bước stateful nhưng chỉ bật bằng cấu hình riêng và được bảo vệ bằng token, không trở thành API nghiệp vụ công khai. Nhờ đó cùng collection có thể phục vụ debug bằng Desktop và regression bằng CLI mà vẫn review, tự động hóa và audit được.

# 3. Thiết kế bộ kiểm thử API cho Andv-LMS

## 3.1. Nguyên tắc thiết kế & mô hình dữ liệu

Bộ kiểm thử bám workflow và ranh giới trách nhiệm thay vì chỉ bám danh sách route. Các nhóm system/auth kiểm tra contract; protected/admin kiểm tra 401/403; workflow kiểm tra chuỗi có trạng thái; edge kiểm tra invalid input, missing resource, forbidden access và invalid webhook. Dữ liệu được seed theo tên deterministic để tái chạy, còn mỗi request có assertions cho status, payload, quyền và hệ quả dữ liệu. Thiết kế này tạo ba lớp kiểm soát: contract xác minh schema/status, workflow xác minh state transition, edge xác minh input/quyền sai; nhờ đó coverage gắn với rủi ro nghiệp vụ thay vì chỉ đếm endpoint. Cơ cấu collection được tổng hợp trong [Bảng 3].

<a id="bang-3"></a>

Table: Bảng 3. Tổ chức collection Bruno trong dự án Andv-LMS

Nhóm collection | Số file `.bru` | Mục tiêu kiểm thử chính | Ví dụ workflow hoặc request đại diện
--- | --- | --- | ---
`system` | 2 | Kiểm tra backend health và OpenAPI document | `health.bru`, `openapi-json.bru`
`auth-contract` | 5 | Kiểm tra hợp đồng session và email-exists | Session unauthorized, email validation, email exists valid
`protected-routes` | 9 | Kiểm tra 401 khi chưa xác thực ở route người dùng | Enrolled courses, lesson content, checkout confirm, profile me
`admin-routes` | 19 | Kiểm tra 401 ở route quản trị | Dashboard stats, course create, lesson update, users list
`auth-workflows` | 4 | Đăng nhập và xác minh session user/admin | Login user, login admin, verify session
`user-workflows` | 3 | Đọc và cập nhật hồ sơ cá nhân | Get profile me, update valid, invalid phone
`course-workflows` | 8 | Kiểm tra course-player workflow cho dữ liệu đã seed | Public course, sidebar, lesson content, complete lesson
`admin-workflows` | 20 | Kiểm tra workflow quản trị khóa học và người dùng | Create course, create chapter, create lesson, reorder, delete
`storage-workflows` | 12 | Tạo presigned URL, upload fixture và xóa media | Upload smoke file, cover image, thumbnail, video
`payment-workflows` | 9 | Kiểm tra Stripe checkout, webhook và mở khóa enrollment | Enroll payment course, signed webhook, enrolled access
`auth-lifecycle-workflows` | 9 | Kiểm tra đăng ký, reset password, sign-out lifecycle | Sign-up, request reset, reset password, session after sign-out
`edge-workflows` | 25 | Kiểm tra invalid input, missing resource và forbidden boundary | Invalid body, not-enrolled forbidden, invalid signature
`desktop-helpers` | 5 | Hỗ trợ Desktop-assisted execution trong môi trường kiểm thử | Seed, check env, export webhook runtime, export OTP
`storage`, `public-courses`, environment và collection root | 6 | Kiểm tra authorization storage, public course và cấu hình collection | Presigned unauthorized, list courses, environment variables

## 3.2. Kiểm thử xác thực, phân quyền tài khoản

Better Auth xử lý email/password, đăng ký, session, sign-out và reset password; `/api/v1/auth/session` cung cấp contract riêng cho frontend. Bruno kiểm tra direct session, API V1 session và ba trạng thái unauthorized, user, admin. `auth-workflows` đăng nhập user/admin seed rồi xác minh token, role và cookie, còn `auth-contract` kiểm tra email-exists với dữ liệu hợp lệ/sai và session unauthorized. Bước verify session được đặt ngay sau login để khoanh vùng lỗi auth trước khi chạy workflow phụ thuộc.

`auth-lifecycle-workflows` bao phủ sign-up, reset password bằng OTP, đăng nhập mật khẩu mới, session và sign-out; OTP được xuất thành runtime variable thay vì hard-code. Phân quyền được đánh giá bằng 401 khi chưa đăng nhập và 403 khi user thường gọi admin API, bảo vệ các thao tác course, lesson, profile và dashboard sau khi người dùng đã có session.

## 3.3. Kiểm thử nghiệp vụ khóa học, tiến độ

Nghiệp vụ học tập xoay quanh course, chapter, lesson, enrollment và lesson progress. Public-course tests kiểm tra danh sách published, detail theo slug và 404; course-player tests kiểm tra enrolled list, `is-enrolled`, sidebar, lesson content và lesson thiếu, qua đó mô phỏng đường đi từ trang course tới trình học.

Tiến độ được kiểm tra bằng complete lesson rồi đọc lại trạng thái. Edge tests chặn unauthorized, forbidden khi chưa enrollment và invalid body ở enroll, checkout confirm, lesson complete, kết hợp happy path với access boundary để nội dung chỉ mở cho đúng người dùng.

## 3.4. Kiểm thử chức năng quản trị, hồ sơ

Admin workflow bắt đầu bằng login/session, dashboard stats, users list và profile detail; sau đó thực hiện create/update course, create/reorder chapter, create/update/reorder lesson, đọc lại dữ liệu và kiểm tra public visibility. Các bước delete và missing-resource assertion xác minh cleanup, tránh dữ liệu thừa hoặc xung đột slug/ID khi tái chạy.

Profile được kiểm tra ở user self-service và admin management, gồm đọc/cập nhật hợp lệ, invalid phone và 403 cho user thường. Song song với nhánh thành công, admin-routes kiểm tra 401/403 để ngăn người dùng không có role admin chỉnh sửa nội dung hoặc dữ liệu người khác.

## 3.5. Kiểm thử tích hợp Storage, Stripe Payment

Storage workflow đăng nhập, gọi `/api/v1/storage/presigned`, upload fixture qua URL được cấp rồi xóa qua `/api/v1/storage/files` cho cover, thumbnail, video và smoke file. Đây là kiểm thử end-to-end giữa backend và S3-compatible provider thay vì chỉ xác minh JSON trả về [6]. Các edge tests đồng thời chặn unauthorized, từ chối body thiếu filename/contentType và không xóa khi thiếu key hợp lệ, bảo đảm storage API không cấp quyền hoặc tác động lên media với request không hợp lệ.

Payment workflow kiểm tra user chưa enrollment, tạo Checkout Session, xác minh pending, gửi webhook có payload/chữ ký hợp lệ rồi kiểm tra `enrolled=true`, enrolled list, sidebar và lesson content. Như vậy test đo cả event input, xử lý backend và quyền truy cập sau thanh toán thay vì chỉ HTTP 200, đồng thời phân biệt lỗi webhook với authorization.

Sơ đồ trình tự biểu diễn toàn bộ workflow thanh toán Stripe, xử lý sự kiện webhook và mở khóa quyền truy cập khóa học được thể hiện trong [Hình 4]. Trình tự này mô tả các bước tương tác thời gian thực giữa Bruno Test Runner, Fastify Backend, PostgreSQL, Stripe API và dịch vụ xác minh chữ ký Webhook Verifier.

<a id="hinh-4"></a>

![Hình 4. Sơ đồ trình tự tích hợp Stripe Checkout, Webhook và mở khóa học phần](images/hinh-4-sequence-stripe-webhook.png){width=6.0in}

Nhánh lỗi kiểm tra empty body và invalid signature; backend giữ raw body và `stripe-signature` để xác minh event [5]. Desktop helpers gồm seed, check storage/payment env, export webhook runtime và OTP; các helper này chỉ bật trong môi trường kiểm thử và yêu cầu token riêng, nên không trở thành API nghiệp vụ công khai.

## 3.6. Kiểm thử trường hợp biên, độ bao phủ API

`edge-workflows` gom invalid body, missing resource, not-enrolled boundary và forbidden admin access. Các trường hợp checkout body, webhook signature, not-enrolled lesson và invalid storage body đại diện cho những ranh giới nghiệp vụ quan trọng, giúp xác minh cả happy path lẫn phản hồi khi input hoặc quyền sai.

`docs/testing/bruno-api-coverage.md` liên kết route, request, phase và trạng thái Covered/Not Bruno-suitable, giúp review theo route thay vì chỉ đếm request. Các nhóm backend chính có coverage trực tiếp; social OAuth redirect được ghi Not Bruno-suitable vì phụ thuộc browser/provider. Nhóm lệnh và đối chiếu route được tổng hợp trong [Bảng 4] và [Bảng 5].

<a id="bang-4"></a>

Table: Bảng 4. Nhóm lệnh thực thi Bruno API test trong dự án

Lệnh | Phạm vi chạy | Điều kiện cần có | Giá trị kiểm thử
--- | --- | --- | ---
`npm run test:api` | `system`, `auth-contract`, `public-courses`, `protected-routes`, `admin-routes`, `storage` | Backend đang chạy | Smoke test, contract test nhẹ, unauthorized boundary và public route
`npm run test:api:full` | Authenticated user, profile, course-player, admin workflow và storage workflow | Backend, database, storage env tương thích S3 | Kiểm tra workflow có seed dữ liệu, upload file thật qua presigned URL, tạo và xóa dữ liệu admin
`npm run test:api:payment` | Stripe checkout, webhook có chữ ký hợp lệ và quyền truy cập sau thanh toán | Backend, database, Stripe test env | Kiểm tra enrollment từ trạng thái chưa thanh toán tới mở khóa course sau webhook
`npm run test:api:coverage` | Edge cases và auth lifecycle workflow | Backend và database | Kiểm tra invalid input, forbidden boundary, missing resource, invalid webhook và reset password lifecycle

<a id="bang-5"></a>

Table: Bảng 5. Đối chiếu nhóm route backend với phạm vi Bruno coverage

Nhóm route backend | Ví dụ route | Bruno coverage | Nhận xét đánh giá
--- | --- | --- | ---
System | `/openapi.json`, `/api/v1/health` | Covered | Phù hợp cho smoke check backend và OpenAPI document
Better Auth | `/api/auth/sign-in/email`, `/api/auth/sign-up/email`, `/api/auth/sign-out`, password reset, session | Covered cho các endpoint email/password và lifecycle; social OAuth là Not Bruno-suitable | Email/password phù hợp với Bruno; OAuth redirect nên kiểm thử bằng phương pháp khác
API V1 Auth | `/api/v1/auth/email-exists`, `/api/v1/auth/session` | Covered | Bao phủ validation, unauthorized và authenticated session
Courses | Public course, sidebar, lesson content, enrolled, is-enrolled, enroll, checkout confirm, lesson complete | Covered | Bao phủ happy path, unauthorized, forbidden, not found, invalid body và post-payment access
Profile | `/api/v1/profile/me` GET và PUT | Covered | Bao phủ unauthorized, đọc profile, cập nhật hợp lệ và validation phone
Admin | Dashboard, courses, chapters, lessons, users và profile admin | Covered | Bao phủ unauthorized, forbidden user, admin success, invalid body, missing resource và cleanup
Storage | Presigned upload và delete files | Covered | Bao phủ unauthorized, upload thật qua presigned URL, xóa file và invalid body
Webhook | `/api/v1/webhooks/stripe` | Covered | Bao phủ signed webhook, empty body và invalid signature
Bruno Desktop helpers | Seed, storage env, payment env, export webhook runtime, export OTP | Covered trong Desktop-assisted execution | Chỉ dùng cho môi trường kiểm thử có kiểm soát, không phải API nghiệp vụ công khai

# 4. Thực nghiệm & Đánh giá

## 4.1. Quy trình thực thi kiểm thử tự động

CLI cần backend; full workflow cần database/storage; payment cần Stripe test secrets; coverage cần database. Sau health check và kiểm tra biến môi trường, smoke/contract chạy public và unauthorized routes, full workflow chạy dữ liệu seed, payment kiểm tra trạng thái trước/sau webhook, còn edge/lifecycle tạo input sai riêng biệt. `npm run test:api`/`test:api:all` chạy tuần tự 142 request; các runner chuyên biệt dùng `--bail` để dừng khi lỗi.

Desktop dùng cùng collection nhưng cho phép dừng tại login, presigned upload hoặc webhook để kiểm tra cookie và runtime variables; helper seed/check env/export hỗ trợ payment và auth lifecycle. Sau khi điều tra, cùng request được chạy lại bằng CLI mà không tạo collection thứ hai, giữ một nguồn kiểm thử trong Git.

Lưu đồ quy trình thực thi kiểm thử tự động bằng Bruno CLI được thể hiện trong [Hình 5]. Lưu đồ minh họa rõ 5 giai đoạn chính từ khởi động backend, kiểm tra biến môi trường và seed dữ liệu, thực thi kiểm thử smoke, kiểm thử workflow tích hợp cho đến kiểm thử ranh giới lỗi và đánh giá độ bao phủ.

<a id="hinh-5"></a>

![Hình 5. Lưu đồ quy trình thực thi kiểm thử tự động với Bruno CLI](images/hinh-3-flowchart-bruno-cli.png){width=6.0in}

CLI chuẩn hóa việc chạy lặp lại cho pre-merge và CI/CD, còn Desktop hỗ trợ quan sát response, runtime variables và điều tra từng bước trong quá trình phát triển. Vì cả hai cùng sử dụng file `.bru`, sự khác biệt nằm ở phương thức thực thi chứ không nằm ở nội dung kiểm thử; giao diện quản lý collection và Runner trên Desktop được minh họa ở [Hình 6].

<a id="hinh-6"></a>

![Hình 6. Giao diện quản lý bộ sưu tập và kết quả thực thi kịch bản kiểm thử trên Bruno Desktop](images/hinh-6-giao-dien-bruno-desktop.png){width=6.0in}

## 4.2. Kết quả đạt được & giá trị ứng dụng

Coverage bao phủ các nhóm backend chính; social OAuth được ghi Not Bruno-suitable vì cần browser/provider. Bộ test kiểm tra 401/403, session lifecycle và protected routes; storage đi qua presigned upload/delete, còn payment đi qua checkout, signed webhook và post-payment access. Đây là mức kiểm thử gần integration test giữa backend với provider.

File `.bru` tạo diff rõ, coverage chỉ ra request cần thêm khi route đổi, còn CLI tái chạy regression. Assertions kiểm tra status/schema/state transition, npm scripts chuẩn hóa quy trình và seed hỗ trợ tái tạo dữ liệu. Bốn script thực nghiệm đạt 100% với 138 lượt request và 212 assertions ở [Bảng 6]; [Hình 7] minh họa lần chạy đầy đủ 142 request collection, tức một phạm vi thống kê khác.

<a id="bang-6"></a>

Table: Bảng 6. Kết quả thực thi thực nghiệm các bộ kiểm thử Bruno API

Lệnh npm | Phạm vi kịch bản / Phase | Số Request | Số Assertion | Request PASS | Tỷ lệ PASS | Thời gian (ms)
--- | --- | --- | --- | --- | --- | ---
`npm run test:api` | Smoke & Contract Checks (`system`, `auth-contract`, `public-courses`, `protected-routes`, `admin-routes`, `storage`) | 39 | 113 | 39 | 100% | 4.387 ms
`npm run test:api:full` | Integration Workflows (`auth`, `user`, `course-player`, `admin`, presigned S3 upload & delete) | 47 | 47 | 47 | 100% | 24.638 ms
`npm run test:api:payment` | Stripe Payment Integration (checkout initialization, pending check, signed webhook, activated access) | 13 | 13 | 13 | 100% | 8.333 ms
`npm run test:api:coverage` | Edge Cases & Auth Lifecycle (`invalid body`, `missing resource`, `forbidden access`, `sign-up`, `OTP reset`, `sign-out`) | 39 | 39 | 39 | 100% | 15.742 ms
**Tổng cộng** | **Toàn bộ 4 nhóm kịch bản Bruno API** | **138** | **212** | **138** | **100%** | **53.100 ms**

<a id="hinh-7"></a>

![Hình 7. Màn hình kết quả thực thi tự động toàn bộ bộ kiểm thử Bruno API qua CLI trong Terminal](images/hinh-7-ket-qua-bruno-cli.png){width=6.0in}

Đồ thị phân bố theo 9 nhóm route ở [Hình 8] cho thấy collection có 142 request `.bru` (144 file nếu tính collection root và environment). Một route có thể xuất hiện ở nhiều nhánh, nên số request cần được đọc cùng [Bảng 5] và coverage document. Việc chia phase smoke, full, payment và coverage giúp chọn phạm vi phù hợp cho pre-merge hoặc staging.

<a id="hinh-8"></a>

![Hình 8. Đồ thị phân bố độ bao phủ kiểm thử API theo nhóm route backend](images/hinh-5-do-bao-phu-api.png){width=6.0in}

## 4.3. Hạn chế, hướng phát triển

Bruno không thay thế UI test vì layout, hydration, accessibility, browser interaction và rendering vẫn cần Jest, Testing Library hoặc browser test. Các workflow ngoài còn phụ thuộc access key, bucket, Stripe secret/webhook secret và URL chính xác; check-env hỗ trợ chẩn đoán nhưng CI/CD vẫn cần quản lý secret và staging chặt chẽ. Bruno cũng không tối ưu cho OAuth redirect, load test hoặc security chuyên sâu, nên các nội dung này cần browser test, k6/Gatling, fuzzing, scanning và threat modeling. Hướng phát triển là đưa CLI vào CI/CD theo phase, xuất JUnit/Allure và tự đối chiếu route với coverage; đồng thời bổ sung fuzzing, k6, seed đa môi trường, secret runtime, negative enrollment tests và kiểm tra storage cleanup.

# 5. Kết luận

Báo cáo đã nghiên cứu Bruno theo Git-friendly workflow và thử nghiệm trên Andv-LMS, bao phủ Bru Markup, file-based collection, assertions, scripting, variables, CLI/Desktop cùng các workflow xác thực, học tập, quản trị, storage, payment, webhook và edge cases. Phần thực nghiệm cho thấy cách tiếp cận này áp dụng được cho hệ thống nhiều tầng mà không tách test artifact khỏi source repository. Các ranh giới auth, enrollment, payment và storage được biểu diễn bằng request có expected result; collection kiểm soát workflow stateful từ login tới lesson access, admin cleanup, presigned upload và payment webhook; còn coverage document liên kết route với request. Giá trị của giải pháp vì vậy không chỉ nằm ở số request pass mà còn ở khả năng giải thích mỗi request đang bảo vệ hợp đồng hoặc ranh giới nghiệp vụ nào, giúp review và bảo trì dài hạn.

Bruno không thay thế unit, integration, frontend, browser, performance hay security test, nhưng tạo ra lớp API regression gần business workflow, nhẹ để tự động chạy và rõ để review bằng Git. Trong phạm vi Andv-LMS, lựa chọn Bruno gắn với yêu cầu kiểm soát dữ liệu, khả năng bảo trì và đà phát triển mạnh của hệ sinh thái local-first, Git-friendly. Khi route, schema hoặc workflow thay đổi, collection có thể được cập nhật cùng pull request, chạy lại bằng CLI và đối chiếu coverage; CI/CD, reporting, fuzzing, k6 và coverage automation là các hướng phát triển tiếp theo. Đây là nền tảng thực dụng để mở rộng kiểm thử trong khi vẫn giữ ranh giới rõ giữa API test, browser test và performance test.

# Tài liệu tham khảo

[1] Fowler M. TestPyramid. martinfowler.com. 2012. Available from: https://martinfowler.com/bliki/TestPyramid.html

[2] Fastify. Fastify Documentation. OpenJS Foundation. Accessed 2026 Jul 9. Available from: https://fastify.dev/docs/

[3] Vercel. Next.js Documentation. Vercel. Accessed 2026 Jul 9. Available from: https://nextjs.org/docs

[4] Better Auth. Better Auth Documentation. Better Auth. Accessed 2026 Jul 9. Available from: https://www.better-auth.com/docs

[5] Stripe. Webhooks guide and signature verification documentation. Stripe. Accessed 2026 Jul 9. Available from: https://docs.stripe.com/webhooks

[6] Amazon Web Services. Sharing objects with presigned URLs. Amazon S3 User Guide. Accessed 2026 Jul 9. Available from: https://docs.aws.amazon.com/AmazonS3/latest/userguide/using-presigned-url.html

[7] Bruno. Bruno Documentation. Usebruno.com. Accessed 2026 Jul 9. Available from: https://docs.usebruno.com/

[8] Postman. Postman Learning Center: Collections and API testing documentation. Postman. Accessed 2026 Jul 9. Available from: https://learning.postman.com/docs/

[9] Kong Inc. Insomnia Documentation: Collections, environments and Git Sync. Kong Inc. Accessed 2026 Jul 9. Available from: https://docs.insomnia.rest/

[10] Postman. Announcing the deprecation of local Scratchpad. Postman Blog. 2023. Available from: https://blog.postman.com/announcing-deprecation-of-local-scratchpad/

[11] Kong Inc. Insomnia 8.0 release notes and community discussion on forced cloud sync. GitHub Issues. 2023. Available from: https://github.com/Kong/insomnia/issues/6564

[12] Bruno. Bruno open-source API client GitHub repository. GitHub. Accessed 2026 Aug 15. Available from: https://github.com/usebruno/bruno

[13] Bruno. Bruno - Opensource, Sustainability, Privacy, Freedom and Incentives: November 2024 growth update. GitHub Discussions. 2024 Nov 22. Available from: https://github.com/usebruno/bruno/discussions/269

[14] Postman. 2024 State of the API Report. Postman. 2024. Available from: https://voyager.postman.com/doc/postman-state-of-the-api-report-2024.pdf

[15] Bruno. Bruno's 2025: A Year of Relentless Shipping. Bruno Blog. 2026 Jan 4. Available from: https://blog.usebruno.com/bruno-2025-from-idea-to-daily-driver

[16] Bruno. @usebruno/cli package statistics. npm. Accessed 2026 Aug 15. Available from: https://www.npmjs.com/package/@usebruno/cli

[17] Postman. Coming to Postman in March: AI-native capabilities, a new API Catalog, and updated plans and pricing. Postman Blog. 2026. Available from: https://blog.postman.com/new-capabilities-march-2026/
