# Thiết kế cải tổ kiến trúc LMS

Ngày: 2026-10-10. Trạng thái: thiết kế tổng thể đã được duyệt; cập nhật phạm vi Playwright theo yêu cầu người dùng.

## Mục tiêu và phạm vi

Cải tổ kiến trúc nội bộ frontend, backend và Bruno để mỗi phần có trách nhiệm rõ, có thể kiểm chứng độc lập và không phụ thuộc ngược vào công cụ kiểm thử. Giữ Next.js, Fastify, PostgreSQL và cấu trúc monorepo. Bộ công cụ kiểm thử được chốt là Jest + Playwright Test + Bruno, không thêm Vitest. Cho phép đổi API và dữ liệu khi có lợi ích cụ thể, kèm chuyển đổi consumer và kiểm chứng dữ liệu.

Các ràng buộc đã thống nhất:

- Chỉ có bốn thư mục mã nguồn và tài liệu ở gốc: `frontend`, `backend`, `bruno`, `docs`. File cấu hình monorepo vẫn ở gốc. Quy tắc này không tính `.git`, dependency cài đặt và artifact được ignore.
- Không thêm thư mục gốc `tests`, `scripts`, `packages` hay `contracts`.
- Giữ các regression nghiệp vụ có giá trị; thay test yếu bằng kiểm tra tương đương hoặc tốt hơn trước khi bỏ.
- Tận dụng tổ chức và framework hiện có. Tách module theo trách nhiệm thực tế.
- Không đổi giao diện hoặc thêm tính năng kinh doanh ngoài những hành vi được nêu trong thiết kế.

Thành công được đo bằng dependency rõ ràng, contract không viết lặp, xử lý lỗi đúng, test có phạm vi minh bạch và migration bảo toàn dữ liệu. Chưa đặt mục tiêu giảm thời gian chạy hoặc bundle theo tỷ lệ vì chưa có phép đo nền tương ứng.

## Cơ sở từ mã hiện tại

- FE và BE giao tiếp qua HTTP; mã sản phẩm không import tooling Bruno.
- `tests/integration` dùng fixture, manifest và runtime thanh toán trong Bruno; cấu hình integration kế thừa cấu hình Jest Bruno.
- `CourseService` tập trung quản lý nội dung, tiến độ, enrollment, checkout, webhook và thống kê. `authController` truy cập DB trực tiếp.
- Một số response schema course là `{}`; FE tự khai báo response type và sử dụng các tên quan hệ DB như `Chapter`, `Course`, `lessonProgess`.
- `getIndividualCourse` bắt lỗi rồi trả khóa học giả, bao gồm luồng `notFound()` nằm trong cùng khối try. Một số API đọc danh sách chuyển lỗi thành danh sách rỗng.
- Storage hiện nhận key để xóa mà chưa lưu và kiểm tra chủ sở hữu file trong service.
- Giá course và amount enrollment hiện là integer; checkout dự phòng nhân giá với 100 và dùng USD. Không được suy ra mọi dữ liệu lịch sử có cùng đơn vị chỉ từ đường code này.

Baseline kiểm thử trong lượt review: BE 34/34 pass; FE 138 pass, 1 fail do test đọc tài liệu đã bị xóa; Bruno tooling 65/65 pass. Integration PostgreSQL và collection HTTP chưa chạy lại trong lượt review. Hai file tài liệu đang bị xóa trong working tree là thay đổi có sẵn của người dùng.

## Cấu trúc đích và chiều phụ thuộc

```text
frontend/
  src/app/
  src/features/
  src/components/
  src/lib/api/
  tests/                 # Unit, UI, browser E2E với cấu hình riêng
backend/
  src/routes/
  src/controllers/
  src/services/
  src/db/repository/
  src/integrations/      # Adapter Stripe và S3
  scripts/              # Export contract và tiện ích phát triển
  tests/unit/
  tests/integration/
  tests/support/
  drizzle/
bruno/
  tooling/
  tests/
  ...                   # Collection và environment hiện có
docs/
  architecture/
  testing/
  superpowers/specs/
```

Các thư mục khác hiện có bên trong bốn khu vực được giữ khi còn phục vụ chức năng. Sơ đồ biểu diễn các vị trí liên quan đến cải tổ, không phải yêu cầu tạo tất cả thư mục ngay lập tức.

Chiều phụ thuộc được kiểm tra bằng phân tích import, bao gồm alias, type import và dynamic import với đường dẫn tĩnh:

- Mã sản phẩm không import test hoặc Bruno.
- FE không import source BE; FE tiêu thụ artifact contract được sinh ra.
- Test BE không import Bruno. `backend/tests/support` có thể dùng schema DB BE nhưng không dùng manifest hoặc runtime Bruno.
- Tooling Bruno được dùng fixture và DB helper từ `backend/tests/support`. Collection kiểm tra hành vi sản phẩm qua HTTP; helper chỉ chuẩn bị, quan sát phục vụ test và cleanup.
- Test support không phụ thuộc vào tên suite, lifecycle hoặc provider cleanup của Bruno.

Chuyển `tests/integration` về BE. Các test đang kiểm tra công cụ tạo webhook Bruno chuyển về `bruno/tests/integration`. Chuyển script runner/fixture Bruno về `bruno/tooling`, script dữ liệu về backend, script trình bày về docs. Cập nhật mọi reference và npm script trước khi bỏ thư mục gốc cũ.

## API contract

Schema request/response phía BE là nguồn chuẩn. OpenAPI là artifact trao đổi; type HTTP cho FE được sinh vào `frontend/src/lib/api/generated`. Không viết lại DTO bằng tay và không xuất model Drizzle sang FE.

Trước khi sinh type phải hoàn thiện response schema cụ thể cho endpoint trong phạm vi chuyển đổi. Schema và handler TypeScript cần được liên kết bằng suy luận type hoặc kiểm tra tĩnh; lựa chọn thư viện cụ thể được đánh giá khi lập kế hoạch, không duy trì hai bộ contract độc lập.

Đặt artifact OpenAPI đã commit tại `docs/architecture/openapi.json`. Lệnh export phải hoạt động không cần kết nối DB, khóa Stripe/S3 hoặc helper Bruno. App construction cần nhận dependency thay thế hoặc đăng ký contract độc lập; tránh mở DB qua import khi export schema.

Lệnh kiểm tra sinh artifact vào vị trí tạm và so sánh với bản đã commit. CI phát hiện schema, OpenAPI hoặc type FE lệch nhau. Generated type không thay thế runtime validation hoặc test response thực tế.

Quy tắc DTO:

- Dùng tên API thống nhất: `course`, `chapters`, `progress`; ánh xạ rõ từ persistence.
- Response public chỉ có trường public. Không đưa metadata provider và quan hệ DB không cần thiết sang consumer.
- Timestamp dùng chuỗi ISO; nullability, trường bắt buộc và đơn vị tiền phải thể hiện trong schema.
- Lỗi dùng HTTP status phù hợp và payload `{ code, message, details? }`. `details` chỉ chứa thông tin validation an toàn; không lộ stack hoặc lỗi provider nội bộ.
- Mutation có response theo nghiệp vụ: trả resource/identifier hoặc kết quả cần cho consumer; thao tác không cần body dùng 204. Không ép mọi endpoint dùng cùng một success envelope.
- Better Auth giữ giao thức do thư viện quản lý. Chuẩn hóa API ứng dụng và adapter session của ứng dụng, không đổi tùy tiện payload OAuth hoặc giao thức webhook Stripe.

Bruno dùng contract để kiểm tra inventory endpoint, đồng thời giữ assertion nghiệp vụ độc lập. Test schema không đủ chứng minh quyền truy cập, tính đúng của số tiền hoặc isolation giữa người dùng.

## Backend

Giữ cấu trúc routes, controllers, services và repository. Nhóm nghiệp vụ gồm courses, learning, enrollments, payments, users và storage; chỉ tách file/lớp khi có trách nhiệm riêng, không bắt buộc mỗi nhóm có đủ mọi lớp.

- Routes đăng ký schema, authentication và authorization chung. Controller chuyển HTTP input/output. Quyền truy cập resource cụ thể được kiểm tra trong nghiệp vụ.
- Services điều phối nghiệp vụ, nhận dependency qua constructor. Repository chứa query và transaction.
- Stripe/S3 nằm sau adapter với tập thao tác ứng dụng cần. Không tạo framework abstraction dùng chung cho mọi provider.
- Auth controller dùng nghiệp vụ/repository phù hợp thay vì truy cập DB trực tiếp.
- Composition root quản lý config, dependency và đóng kết nối. Test có thể tạo app với dependency giả mà không khởi tạo provider thật.

Checkout confirmation và webhook cùng dùng nghiệp vụ kích hoạt enrollment. Nghiệp vụ kiểm tra user, course, enrollment, customer, amount và currency; xử lý lặp phải idempotent. Lỗi chữ ký/payload khác với lỗi vận hành DB/provider: lỗi vận hành trả trạng thái có thể retry phù hợp, không bị gom thành lỗi payload 400.

Transaction bảo vệ ordering, progress và enrollment trong DB. Không giữ transaction DB trong suốt lời gọi mạng provider. Checkout cần idempotency và trạng thái bền vững để phục hồi nếu provider thành công nhưng lưu kết quả bị lỗi.

## Dữ liệu và migration

Ba thay đổi dữ liệu cần thiết kế migration chi tiết riêng trước khi thi công:

1. **Tiền tệ:** lưu số nguyên theo đơn vị tiền nhỏ nhất cùng currency cho giá và số tiền snapshot lúc checkout. Đối soát đơn vị hiện tại trước backfill; từ chối tự chuyển hàng dữ liệu không xác định. Kiểm tra tràn số và quy tắc rounding. Không dùng giá course hiện tại thay snapshot thanh toán cũ.
2. **Lần thanh toán:** tách payment attempt khỏi enrollment để lưu nhiều lần thử. Attempt có liên kết enrollment, provider session duy nhất khi đã biết, idempotency key, amount/currency snapshot và trạng thái. Không tự tạo lịch sử thanh toán giả cho enrollment cũ. Retention khi xóa user/course cần được quyết định trong thiết kế migration payments, tránh kế thừa cascade một cách vô thức.
3. **Quyền file:** lưu key duy nhất, owner và trạng thái upload/delete. Quyền xóa thuộc chủ sở hữu hoặc admin theo policy. File cũ chỉ gán owner khi có bằng chứng từ dữ liệu; file chưa xác định owner không cho user thường xóa, admin xử lý qua quy trình đối soát. Cleanup khi provider lỗi phải retry được.

Đổi tên field API không bắt buộc đổi tên bảng DB vật lý. Dùng mapper để tránh migration chỉ mang tính thẩm mỹ.

Mỗi migration dùng cách thêm cấu trúc mới, backfill, đối soát, chuyển consumer rồi mới loại cấu trúc cũ. Kiểm thử với dữ liệu mô phỏng lịch sử và dữ liệu lỗi. Ghi rõ điểm mà rollback cần phục hồi backup hoặc sửa tiến thay vì chạy down migration gây mất dữ liệu.

Chưa có thông tin xác nhận về môi trường triển khai, dữ liệu thực tế và client ngoài FE/Bruno. Vì vậy triển khai breaking API hoặc migration trên môi trường dùng chung chỉ được lập lịch sau khi kiểm kê các consumer và dữ liệu. Có thể nghiên cứu và triển khai cục bộ các bước độc lập trước đó. Nếu có consumer không thể cập nhật đồng thời, dùng API/version hoặc adapter tương thích tạm thời với điều kiện gỡ bỏ rõ ràng.

## Frontend

`app` giữ route, layout, metadata, loading/error và ghép trang. Component chỉ thuộc một trang có thể ở `_components`. `features` chứa endpoint theo nghiệp vụ, query/mutation, cache và component dùng lại. `components` chứa UI chung; `lib` chứa transport, cấu hình và tiện ích chung.

Browser/server dùng chung endpoint và generated type. Adapter browser gửi credentials; adapter server chuyển tiếp cookie theo request và dùng internal URL. Không lưu cookie hoặc QueryClient người dùng trong singleton dùng chung giữa các request. Không chuyển cookie LMS sang URL upload provider.

Tách entry point server khỏi hook/component client; server entry có guard tương ứng. Transport thống nhất parse response và lỗi nhưng không chứa điều hướng Next.js. Page/feature quyết định redirect, not-found hoặc error boundary.

TanStack Query quản lý dữ liệu server ở client. SSR prefetch và hook dùng chung query key/options; mutation cập nhật hoặc invalidate đúng phạm vi. Khi đổi phiên đăng nhập phải loại dữ liệu cache của người dùng trước. Form/modal giữ local state; không tạo thêm bản sao dữ liệu server nếu không có lý do cụ thể.

Hành vi lỗi:

- 404 hiển thị không tìm thấy; 401 yêu cầu đăng nhập; 403 hiển thị thiếu quyền.
- Network/5xx hiển thị trạng thái lỗi và thử lại; không đổi thành khóa học giả hoặc danh sách rỗng.
- Control flow `notFound`/redirect không bị catch rồi chuyển thành fallback.
- UI dịch lỗi dựa trên code ổn định. Optimistic update có rollback và xử lý phản hồi chồng nhau; quyền học/thanh toán dựa trên trạng thái BE xác nhận.

## Phân tầng kiểm thử và lệnh chạy

| Nhóm | Phạm vi | Môi trường |
| --- | --- | --- |
| FE Jest | Component, hook, cache, transport, lỗi | jsdom/Node, HTTP giả lập |
| BE unit | Logic service và adapter | Dependency giả |
| BE integration | Repository, transaction, API trong tiến trình | PostgreSQL test riêng |
| Bruno tooling | Runner, helper, fixture lifecycle, cleanup | Unit và integration tách riêng |
| Bruno smoke/core | HTTP và chuỗi nghiệp vụ trên server đang chạy | BE, DB test; helper cho suite có ghi dữ liệu |
| Bruno providers | Checkout test, webhook ký, upload/delete | Stripe test và bucket test |
| FE browser E2E | Đăng nhập, quyền học, tiến độ, UI sau xác nhận thanh toán | Browser, FE, BE, DB test; provider giả có kiểm soát |

Playwright Test được tích hợp ngay giai đoạn 1 tại `frontend/tests/e2e`, cấu hình tại `frontend/playwright.config.ts`, chạy Chromium trước. E2E chạy browser riêng, không bị Jest thu thập nhầm. Dữ liệu E2E được chuẩn bị bằng CLI trong `backend/tests/support`, không import source BE vào test FE và không cần helper Bruno. Mỗi test có scope riêng; cleanup chỉ xóa dữ liệu của scope đó. Luồng đầu tiên gồm đăng nhập email và giữ phiên sau reload, người chưa đăng ký không xem được nội dung bài học, người đã có quyền hoàn thành bài học và thấy tiến độ còn sau reload. Luồng thanh toán và các browser khác thuộc giai đoạn mở rộng. Test provider giả không chứng minh thanh toán thẻ hay webhook delivery thật. OAuth thực và Bruno Desktop cần báo trạng thái riêng nếu chưa kiểm chứng.

Lệnh đích ở gốc:

- `build`: build/type-check sản phẩm; `build:bruno`: tooling.
- `check`: kiểm tra sản phẩm và contract; `check:bruno`: tooling; `check:all`: tổng hợp.
- `test`: alias cho `test:unit`, gồm unit sản phẩm và unit tooling, không cần dịch vụ ngoài.
- `test:integration`: integration BE; `test:bruno:integration`: integration helper.
- `test:api:smoke`, `test:api:core`, `test:api:providers`: phân biệt nhu cầu hạ tầng.
- `test:e2e`: browser; `test:all`: điều phối các nhóm, ghi kết quả chạy/lỗi/bỏ qua. Nhóm bắt buộc thiếu môi trường làm lệnh tổng thất bại, không âm thầm báo xanh.

Giữ alias lệnh cũ có thông báo chuyển đổi trong giai đoạn di chuyển. Root config điều phối, còn config Jest/TypeScript/tooling thuộc khu vực sở hữu. Không thêm thư mục gốc cho CI; pipeline cụ thể phụ thuộc hệ thống CI được chọn.

Giữ test race, rollback, payment replay, owner isolation và cleanup recovery. Thay kiểm tra substring source bằng kiểm tra dependency hoặc hành vi tương ứng. Xóa test tài liệu chỉ sau khi xác định yêu cầu tài liệu đã được bỏ; không phục hồi tài liệu người dùng đã xóa chỉ để làm xanh test.

## Thứ tự thực hiện và nghiệm thu

Đây là thiết kế tổng thể. Mỗi giai đoạn có kế hoạch và nghiệm thu riêng; không gộp toàn bộ thành một lần viết lại.

1. **Nền tảng test và cấu trúc:** di chuyển test/scripts, tách support khỏi Bruno, tách config/lệnh, khóa chiều dependency; tích hợp Playwright Test ngay với đăng nhập, quyền vào bài học và hoàn thành bài học. Nghiệm thu: BE test độc lập với Bruno, collection/helper giữ lifecycle hiện có, ba luồng browser tối thiểu chạy qua FE–BE thật và DB test, không còn thư mục mã nguồn gốc ngoài bốn thư mục đã chốt.
2. **Contract và khởi tạo BE:** hoàn thiện schema, xuất OpenAPI không hạ tầng, generated type, tách composition và adapter. Nghiệm thu: contract drift bị phát hiện; runtime response phù hợp schema; giữ hành vi endpoint trước khi bắt đầu đổi API.
3. **Luồng nghiệp vụ và consumer:** tách service/repository theo trách nhiệm; chuyển từng nhóm endpoint sang DTO/lỗi mới cùng FE và Bruno. Nghiệm thu: consumer nhất quán, quyền và regression DB được giữ, bỏ fallback giả, SSR/cache đúng hành vi. Không để FE dùng contract của phiên bản khác với BE đang phục vụ.
4. **Migration nghiệp vụ:** tiền tệ/payment attempts và quyền file là các phần việc có thiết kế chuyển đổi riêng. Nghiệm thu: backfill đối soát được, lỗi/retry/concurrency được kiểm chứng, có phương án phục hồi và xử lý dữ liệu lịch sử.
5. **Mở rộng browser và quy trình tổng:** mở rộng E2E sang UI xác nhận thanh toán sau khi ổn định contract payments, cập nhật README/AGENTS và báo cáo thực thi. Nghiệm thu: phân biệt rõ test chạy thật với skip/manual, lệnh tổng trả exit code đúng và các nhóm bắt buộc pass.

Mỗi đợt có kiểm tra thay đổi contract, import boundary, build/type-check, test liên quan và báo cáo giới hạn. Migration và collection ghi dữ liệu chạy trên DB/provider test riêng. Không dùng số lượng test pass làm bằng chứng thay thế coverage nghiệp vụ.

## Điều kiện chuyển sang lập kế hoạch

Người dùng duyệt spec này trước khi lập kế hoạch triển khai. Kế hoạch đầu tiên tập trung giai đoạn nền tảng test/cấu trúc, bảo toàn các quyết định kiến trúc phía sau. Các lựa chọn công cụ sinh type, browser runner và dependency mới phải được xác minh tương thích với phiên bản repo trong quá trình lập kế hoạch. Việc duyệt spec không tự động cho phép chạy migration hoặc triển khai trên môi trường dùng chung.
