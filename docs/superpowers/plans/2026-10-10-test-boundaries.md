# Test Boundaries Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Hoàn thành giai đoạn 1 với Jest + Playwright Test + Bruno: test BE độc lập với Bruno, fixture chung có owner rõ và mã nguồn gốc chỉ nằm trong frontend, backend, bruno, docs.

**Architecture:** Backend sở hữu DB test harness và các hàm dựng dữ liệu LMS thuần. Bruno dùng các hàm này nhưng giữ manifest, recovery và provider cleanup riêng. Mỗi khu vực có cấu hình test và type-check riêng; root chỉ điều phối lệnh.

**Tech Stack:** TypeScript, npm workspaces, Jest/ts-jest ESM, Drizzle/PostgreSQL, Bruno CLI 3.5.0; giữ phiên bản hiện tại; thêm @playwright/test tại frontend và Chromium với phiên bản được khóa trong lockfile, không thêm Vitest.

**Spec:** `docs/superpowers/specs/2026-10-10-lms-architecture-design.md` — đã được người dùng duyệt trong hội thoại.

## Global Constraints

- Không thêm thư mục gốc `tests`, `scripts`, `packages` hay `contracts`.
- Mã sản phẩm không import test hoặc Bruno.
- Test BE không import Bruno.
- Giữ các regression nghiệp vụ có giá trị; thay test yếu bằng kiểm tra tương đương hoặc tốt hơn trước khi bỏ.
- Không đổi giao diện hoặc thêm tính năng kinh doanh ngoài những hành vi được nêu trong thiết kế.
- Giai đoạn này không đổi API, schema DB, policy file hoặc hành vi payment.
- Không khôi phục hai tài liệu đang bị xóa, không stage thay đổi của người dùng. Không publish/push hay chạy migration trên DB đang sử dụng.

## Review Focus

1. Setup Bruno lỗi giữa DB commit và manifest commit vẫn phục hồi được; kiểm chứng Task 2 bằng regression hiện có.
2. Cleanup fixture không xóa dữ liệu run khác hoặc tài khoản không liên quan; kiểm chứng Task 2/3 với hai scope và sentinel.
3. SQL trigger test rollback vẫn thực sự tác động fixture sau khi đổi namespace; kiểm chứng Task 3 bằng trạng thái DB trước/sau lỗi.
4. Di chuyển scripts không làm sai thư mục output hoặc chế độ ESM/CommonJS; kiểm chứng Task 4 qua syntax check và kiểm tra đường dẫn.
5. Jest không bỏ sót/chạy trùng test integration và inventory không trỏ file cũ; kiểm chứng Task 1/3/6 qua discovery và inventory validation.

## Phạm vi và bản đồ file

Kế hoạch này chỉ thực hiện giai đoạn nền tảng. OpenAPI/generated types, cải tổ service và FE, migration tiền/payment/file, E2E thanh toán, các browser bổ sung và `test:all` là các kế hoạch tiếp theo. Playwright Chromium cùng ba luồng cơ bản được tích hợp ngay trong kế hoạch này. Không thêm lệnh giả báo pass cho các nhóm chưa có.

| Nguồn | Đích hoặc thay đổi |
| --- | --- |
| `backend/tests/*.test.ts` | `backend/tests/unit/*.test.ts` |
| `tests/helpers/integrationDatabase.ts` | `backend/tests/support/integrationDatabase.ts` |
| `tests/integration/setup.ts` | `backend/tests/support/integration.setup.ts` |
| `tests/integration/*.test.ts` | `backend/tests/integration/*.test.ts`, tách test Bruno như Task 3 |
| `bruno/tooling/fixtures/fixtures.ts` | Giữ lifecycle, dùng row builder mới từ BE |
| `backend/tests/support/lmsRows.ts` | Tạo mới: dựng dữ liệu thuần, không I/O/provider/manifest |
| `backend/tests/support/productFixtures.ts` | Tạo mới: setup/cleanup cho test BE |
| `backend/tests/support/paymentEvents.ts` | Tạo mới: payload/signature cho regression BE |
| `backend/jest.integration.config.mjs` | Tạo mới: integration BE độc lập |
| `bruno/jest.integration.config.mjs` | Tạo mới: integration tooling |
| `bruno/tsconfig.tests.json` | Tạo mới: kiểm tra type test tooling |
| `backend/scripts/check-boundaries.mjs` | Tạo mới: kiểm tra chiều import toàn repo |
| `backend/tests/unit/architecture-boundaries.test.ts` | Tạo mới: kiểm thử bộ phân tích import |

## Task 1: Đưa DB harness về BE và tách cấu hình integration

**Files:** Di chuyển harness/setup theo bảng; sửa `backend/jest.config.js`, `backend/tsconfig.jest.json`, `bruno/jest.config.mjs`, `bruno/tsconfig.json`, `package.json`; tạo hai integration config và `bruno/tsconfig.tests.json`; sửa import harness trong `bruno/tooling/brunoAuthLifecycleRuntime.ts`, `bruno/tooling/fixtures/fixtures.ts`, `bruno/tests/bruno-integration-database.test.ts`, hai file `bruno/tests/integration/*.test.ts` và các test integration hiện tại.

**Interfaces:** Giữ `requireTestDatabaseUrl(env?) -> string` và `openIntegrationDatabase(env?) -> Promise<{ db, close(): Promise<void> }>` như hiện tại. Setup integration bắt buộc `TEST_DATABASE_URL` và tên DB test trước import sản phẩm. Cấu hình BE không kế thừa Bruno.

- [ ] Ghi lại danh sách test bằng Jest `--listTests --runInBand` cho BE, FE, Bruno tooling và integration hiện tại; lưu kết quả tạm ngoài repo để so sánh cuối đợt.
- [ ] Di chuyển harness/setup, sửa đường dẫn schema BE. Chuyển test validation harness từ `bruno/tests/bruno-integration-database.test.ts` sang `backend/tests/unit/integration-database.test.ts`, giữ các assertion từ chối URL không hợp lệ.
- [ ] Di chuyển 13 test BE hiện có vào `backend/tests/unit`, sửa relative import và đường dẫn `readFile` theo từng test; giữ `backend/tests/jest.setup.ts` làm setup unit.
- [ ] Tạo config BE integration dùng ts-jest ESM, `rootDir` là backend, chỉ match `tests/integration/**/*.test.ts`, maxWorkers 1. Trong bước chuyển tiếp thêm đúng đường dẫn các product integration còn ở root; bỏ pattern này trong Task 3.
- [ ] Tạo config Bruno integration chỉ match `bruno/tests/integration/**/*.test.ts`, setup trỏ harness BE, transform dùng tsconfig test Bruno. Unit Bruno tiếp tục loại integration. Xóa config integration root sau khi thay script trỏ config mới.
- [ ] Thêm `test:bruno:integration`; `test:integration` chỉ gọi BE integration. Thêm `typecheck:tests` tại BE và `typecheck:bruno:tests` ở root để compile test bằng tsconfig tương ứng, không chỉ dựa vào ts-jest isolated transpilation.
- [ ] Chạy unit BE và Bruno riêng, hai lệnh integration với `--listTests --runInBand`, hai lệnh type-check test. Kỳ vọng không trùng test giữa các nhóm; test harness pass. Nếu chưa có DB test, discovery không được báo là integration đã pass.
- [ ] Commit riêng: `refactor: assign integration harness and configs to their owners`.

## Task 2: Tách row builder khỏi lifecycle Bruno

**Files:** Tạo `backend/tests/support/lmsRows.ts`, `backend/tests/unit/lms-rows.test.ts`; sửa `bruno/tooling/fixtures/fixtures.ts`, `bruno/tooling/fixtures/content.ts` khi cần; giữ `bruno/tooling/fixtures/types.ts` và `runStore.ts` là owner manifest.

**Interfaces:** `FixtureRows` có các mảng typed bằng `$inferInsert`: users, accounts, userProfiles, courses, chapters, lessons, enrollments, lessonProgress. `LmsRowsInput` gồm `actors` (admin/learnerA/learnerB với id, email, password), `ids: Record<string,string>`, `passwordHash: string`, `now: Date`, `assetPrefix: string`, `omitLearnerA: boolean`, `includeArchivedEnrollments: boolean`. `buildLmsRows(input: LmsRowsInput): FixtureRows` thuần, không import type Bruno và không đọc env.

- [ ] Ánh xạ nhánh suite: `omitLearnerA = (suite === "auth")`, `includeArchivedEnrollments = (suite === "learning-access")`. Enrollment và progress vẫn lọc theo user thực sự được tạo như hiện tại. Trích các assertion kiểm tra Published/Draft/Archived, pending giá 49, active/pending enrollment và progress isolation vào test builder. Các giá trị là fixture hiện có, không đổi đơn vị tiền.
- [ ] Viết test với hai tập ID khác nhau; assert tập user/course ID không giao nhau, các FK trỏ đúng scope, `omitLearnerA` không tạo credential/profile cho learnerA. Chạy test mới, kỳ vọng fail do builder chưa tồn tại.
- [ ] Đưa phần dựng rows sang builder; Bruno tiếp tục tạo ID/email/password như cũ và truyền `assetPrefix = bruno-fixtures/<runId>`. Giữ output các fixture mà collection đang tiêu thụ. Nội dung TipTap dùng hàm thuần đặt trong file builder hoặc helper cùng BE; `getBrunoPassword` vẫn ở Bruno.
- [ ] Trong `setupRun`, giữ lock, active retry, persist preparing trước transaction, persist active sau transaction. Builder không ghi DB, không quản lý manifest. Không chuyển `cleanupRun` hoặc provider discovery sang BE.
- [ ] Chạy unit builder và toàn bộ Bruno unit. Với DB test riêng, chạy `npm run test:bruno:integration -- --runInBand`: các regression setup persistence failure, retry không mất ledger, cleanup bảo toàn run khác và late auth request đều phải pass.
- [ ] Commit riêng: `refactor: share LMS fixture rows without Bruno lifecycle dependencies`.

## Task 3: Tách hoàn toàn product integration khỏi Bruno

**Files:** Tạo `backend/tests/support/productFixtures.ts`, `backend/tests/support/paymentEvents.ts`, `backend/tests/integration/product-fixtures.test.ts`; chuyển sáu test từ `tests/integration`; tạo `bruno/tests/integration/bruno-payment-runtime.test.ts`; sửa `bruno/coverage/inventory.json`, integration configs và đường dẫn tham chiếu trong tooling/tests.

**Interfaces:** `ProductFixtures = { scope: string; actors: LmsRowsInput['actors']; ids: Record<string,string> }`. `setupProductFixtures(scope: string): Promise<ProductFixtures>` và `cleanupProductFixtures(fixtures: ProductFixtures): Promise<void>` chỉ dùng DB test. ID theo `test-<scope>-<name>`, scope lấy `crypto.randomUUID()` ở từng suite. Setup đặt `omitLearnerA: false`, `includeArchivedEnrollments: true` để test chọn resource; password fixture là `LmsTest123!` được hash bằng Better Auth. Cleanup theo ID chính xác, không match prefix và không gọi provider.

- [ ] Viết integration `product-fixtures.test.ts`: tạo hai scope và user/course sentinel không thuộc scope; cleanup A hai lần; assert A hết, B và sentinel còn; cleanup phần còn lại trong finally. Chạy test mới, kỳ vọng fail do helper chưa tồn tại.
- [ ] Cài setup/cleanup dùng builder Task 2 và DB harness Task 1. Setup chạy transaction, không reset dữ liệu có sẵn. Cleanup course/user đã biết theo ID, dùng cascade hiện có. Đóng kết nối trong finally; không xóa toàn bảng.
- [ ] Di chuyển course-access, course-ordering, course-deletion, checkout-confirmation, payment-activation và database-harness sang BE; thay fixture Bruno bằng `ProductFixtures`, bỏ đọc manifest. Teardown chạy cleanup trước đóng client, dùng finally để vẫn đóng khi cleanup lỗi.
- [ ] Chuyển test `buildRunPaymentEvent` nằm trong payment-activation sang file Bruno integration mới, giữ setup/cleanup RunRef ở đó. Giữ các test activateEnrollment, amount/owner/replay/concurrency tại BE.
- [ ] Tạo `paymentEvents.ts` chỉ cho test BE: `checkoutCompletedPayload(session: Partial<Stripe.Checkout.Session>, eventId: string): string`, dựng event checkout.session.completed với session truyền vào; `signWebhook(payload: string, secret: string): string`, dùng test-header helper của Stripe SDK đã cài. Chuyển từng biến thể webhook BE sang session override; không import payload builder Bruno. Giữ các assertion chữ ký, unpaid, owner/course/enrollment/amount sai và replay.
- [ ] Đổi điều kiện trigger rollback từ LIKE `bruno-admin-courses-%` sang ID chapterB chính xác của fixture. Giữ trigger/function trong try/finally; assert reorder thất bại và vị trí từng chapter sau lỗi bằng trạng thái trước đó. Không chỉ assert HTTP status.
- [ ] Cập nhật mọi đường dẫn inventory đến vị trí BE mới, giữ scenario ID và purpose. Bỏ transitional testMatch Task 1. Xóa `tests/package.json`, `tests/biome.json` và thư mục root tests khi mọi file đã có owner.
- [ ] Chạy type-check test; chạy hai nhóm integration với DB riêng; chạy Bruno inventory unit và `test:api:coverage` với môi trường test, không cung cấp evidence giả. Kỳ vọng tất cả regression cũ có nhóm mới; không còn import Bruno trong BE tests.
- [ ] Commit riêng: `refactor: decouple backend regressions from Bruno fixtures`.

## Task 4: Phân bổ scripts và tách lệnh sản phẩm khỏi tooling

**Files:** Di chuyển `scripts/run-bruno-{payment,edge-lifecycle,workflows}.mjs` và `scripts/create-bruno-fixtures.mjs` vào `bruno/tooling`; chuyển `scripts/prepare-youtube-sample-courses.mjs` vào `backend/scripts`; chuyển `scripts/build_presentation.js` vào `docs/presentation/build_presentation.js`; sửa `package.json`, `backend/package.json`, config Biome/TS liên quan và README tham chiếu.

**Interfaces:** Giữ CLI args/exit code của script cũ. Root npm aliases vẫn hoạt động. Không giữ shim trong thư mục scripts gốc. Đường dẫn tính từ file thay vì giả định cwd khi có thể; generated output nằm trong khu vực owner.

- [ ] Đọc các phép tính root/input/output và chỗ script tự chạy trước khi di chuyển; không thực thi script tải video, tạo slide hoặc ghi đè fixture để thử đường dẫn.
- [ ] Di chuyển file; sửa import runner thành `./run.mjs`. Script course mặc định ghi `backend/sample-courses`, vẫn tôn trọng output arg; cập nhật ignore và hướng dẫn nếu có thay đổi đường dẫn mặc định. Script slide giữ output `docs/presentation/bruno-lms-presentation.pptx` và input hình dưới `docs/report/images`.
- [ ] Thêm `test:unit` chạy BE, FE và tooling unit; `test` gọi `test:unit`. `build` chỉ build hai workspace. `check` chỉ kiểm tra sản phẩm cùng support/scripts BE; `check:bruno` kiểm tra tooling/tests Bruno. `check:all` tổng hợp cả hai. Contract check được thêm ở giai đoạn 2, không tạo stub.
- [ ] Giữ `test:api`, `test:api:all`, payment/storage/core và các alias legacy. Chưa thêm `test:api:providers` hoặc test:all trong giai đoạn này để tránh thay runner ngoài phạm vi.
- [ ] Kiểm tra script JS/MJS bằng `node --check <đường-dẫn>`; kiểm tra root/output qua code review. Chạy unit runner hiện có để xác nhận alias và report handling không đổi. Không chạy generator PPTX trong bước này.
- [ ] Chạy `npm run build --workspace=@andv-lms/backend`, `npm run build:bruno`, `npm run check:all`; chạy build FE khi có config build hợp lệ. Ghi rõ lỗi môi trường nếu có; không khẳng định build pass từ type-check riêng.
- [ ] Commit riêng: `refactor: relocate project scripts and separate tooling commands`.

## Task 5: Tích hợp Playwright với FE và BE thật

**Files:** Tạo `frontend/playwright.config.ts`, `frontend/tests/e2e/fixtures.ts`, `frontend/tests/e2e/auth.e2e.ts`, `frontend/tests/e2e/learning.e2e.ts`, `frontend/tests/e2e/run-server.mjs`, `backend/tests/support/e2e-fixtures.ts`; sửa `frontend/package.json`, root `package.json`, `package-lock.json`, `frontend/jest.config.js`, `.gitignore`, tài liệu kiểm thử.

**Interfaces:** CLI BE nhận `setup --scope <uuid>` hoặc `cleanup --scope <uuid>`, dùng `setupProductFixtures`/`cleanupProductFixtures` ở Task 3. Setup xuất đúng một JSON `ProductFixtures` ra stdout, thông báo chẩn đoán ra stderr; scope phải là UUID. Cleanup dựng lại tập ID xác định từ scope, không cần lưu manifest có password. Fixture Playwright chạy CLI bằng child process với args riêng, parse kết quả và cleanup trong finally; không import mã BE và không dùng helper Bruno.

- [ ] Xác minh Node hiện có và engines của bản @playwright/test định cài; chọn bản stable tương thích, lưu exact version tại frontend và khóa package-lock. Cài Chromium tương ứng. Không nâng Node hoặc framework ngầm để cài bản mới nhất.
- [ ] Viết test CLI BE trong `backend/tests/integration/e2e-fixtures.test.ts`: setup UUID, đọc JSON, cleanup hai lần không lỗi và bảo toàn scope khác; scope không hợp lệ hoặc thiếu TEST_DATABASE_URL phải exit khác 0 trước khi ghi DB. Chạy test trước implementation để xác nhận failure đúng lý do.
- [ ] Implement CLI BE; reuse Task 3, không thêm endpoint test vào app. E2E fixture đặt thumbnail/video của các lesson dùng kiểm tra thành null để không phụ thuộc tải S3; không thay đổi schema hoặc hành vi sản phẩm. Cleanup cố định theo scope; cung cấp lệnh recovery cho trường hợp process bị kill và finally không chạy.
- [ ] Cấu hình `testDir: ./tests/e2e`, `testMatch: **/*.e2e.ts`, Chromium, workers 1, retries 0, forbidOnly trên CI, screenshot only-on-failure, trace retain-on-failure. Output/report dưới `frontend/test-results` và `frontend/playwright-report`, được ignore. Jest loại hẳn tests/e2e; tsconfig Jest cũng loại file E2E nếu type-check bị thu thập nhầm.
- [ ] Dùng webServer do Playwright sở hữu, `reuseExistingServer: false`: BE tại `http://localhost:5002`, FE tại `http://localhost:3002`. Wrapper run-server chạy BE từ source với NODE_ENV=test hoặc build/start FE với NODE_ENV=production; biến PUBLIC_API_URL=http://localhost:5002 được đặt cả khi build lẫn start, INTERNAL_API_URL cùng địa chỉ, FRONTEND_URL=http://localhost:3002 và auth base/trusted origin khớp hai địa chỉ này. Không tái sử dụng server development đang chạy.
- [ ] Wrapper kiểm tra TEST_DATABASE_URL bằng harness trước khi spawn; truyền DATABASE_URL đó cho BE và CLI fixture. Truyền env qua object của child process, không ghép URL/password vào shell command. Cung cấp cấu hình test cho Arcjet/email và env FE bắt buộc theo cách hiện có; không thêm bypass bảo mật vào sản phẩm. Server readiness kiểm tra health BE và trang login FE. Forward signal và đóng process khi kết thúc, build/server lỗi phải làm test fail.
- [ ] Tạo fixture per-test với UUID mới và browser context mới; không ghi password/cookie ra report log. Dùng locale vi cố định, locator theo role/label từ nội dung hiện có; không sleep cố định. Không intercept auth/course/progress API trong ba luồng cốt lõi.
- [ ] Viết `auth.e2e.ts`: vào login, nhập learnerA qua UI, submit, assert tới dashboard; reload vẫn thấy trang đã đăng nhập. Browser gửi cookie thật tới BE, không chèn cookie để bỏ qua bài test login.
- [ ] Viết `learning.e2e.ts`: learnerA đăng nhập, mở unenrolled course lesson, assert không thấy nội dung bảo vệ và UI điều hướng/trạng thái từ chối đúng hành vi hiện tại; mở active lesson, bấm hoàn thành, assert completed và reload vẫn completed. Browser context riêng của learnerB mở active lesson phải chưa completed. Các test học tập có thể login qua API thật để giảm chi phí, không mock session.
- [ ] Thêm `test:e2e` tại frontend và root; `test:e2e:install` cài Chromium. `npm test` vẫn chỉ gọi Jest. Chạy `npm run test:e2e --workspace=@andv-lms/frontend -- --list` và Jest listTests để xác nhận không thu thập chéo.
- [ ] Chạy toàn bộ E2E hai lần trên DB test đã migrate, kỳ vọng đều pass và cleanup không ảnh hưởng scope khác. Kiểm tra trường hợp port bận, thiếu DB và build lỗi không được thành skip/pass. Nếu tìm thấy bug sản phẩm, báo cụ thể; không làm yếu assertion để có kết quả xanh hoặc tự mở rộng refactor ngoài kế hoạch.
- [ ] Commit riêng: `test: add Playwright login and learning journeys`.

**Nguồn thiết kế:** [Next.js testing](https://nextjs.org/docs/app/guides/testing), [Playwright webServer](https://playwright.dev/docs/test-webserver). Đối chiếu tài liệu stable và engines tại thời điểm cài đặt; không dùng experimental Next test mode.

## Task 6: Khóa dependency và nghiệm thu giai đoạn

**Files:** Tạo `backend/scripts/check-boundaries.mjs`, `backend/tests/unit/architecture-boundaries.test.ts`; sửa root `package.json`, `README.md`, `AGENTS.md`, `bruno/README.md`; tạo `docs/testing/test-boundaries-verification.md`.

**Interfaces:** `checkBoundaries(root: string): Promise<Array<{ importer: string; target: string; rule: string }>>`; CLI in đường dẫn vi phạm, exit 1 khi có vi phạm. Dùng TypeScript compiler API có sẵn để parse import/export, require literal và dynamic import literal; resolve bằng config phù hợp với file, chuẩn hóa realpath. Không dùng substring `bruno` để phân loại dependency.

- [ ] Viết unit bằng repo fixture tạm: BE test import Bruno bị chặn; product import tests bị chặn; FE alias trỏ BE bị chặn; type-only/re-export/dynamic import literal cũng bị chặn; Bruno tooling import BE support được phép; chuỗi/comment chứa đường dẫn không gây lỗi. Chạy test, kỳ vọng fail trước implementation.
- [ ] Implement checker theo rule spec. Cho phép tooling coverage import app BE và helper import schema/config BE như hiện tại. Checker không coi mọi import BE từ Bruno là lỗi. Thêm `check:boundaries` vào `check`.
- [ ] Chạy checker trên repo sau Task 5, kỳ vọng không vi phạm. Kiểm tra file tracked và import còn tham chiếu root tests/scripts bằng `rg`, phân biệt tài liệu lịch sử với cấu hình thực thi. Không xóa lịch sử bằng replace toàn repo.
- [ ] Cập nhật README/AGENTS/Bruno README: vị trí file, đơn vị test, lệnh, môi trường bắt buộc, cleanup và alias. Ghi rõ root test không chạy integration; Bruno unit pass không tương đương collection pass.
- [ ] Chạy discovery và đối chiếu baseline Task 1 theo nội dung test, tính cả test payment chuyển nhóm; không yêu cầu số lượng suite giữ nguyên khi đã tách file. Chạy BE unit, FE unit, Bruno unit, type-check test, boundary check, build/check, hai nhóm DB integration và Playwright E2E Task 5.
- [ ] Với BE/helper trên DB test riêng, chạy Bruno smoke/core để kiểm tra lifecycle sau tách fixture. Chạy payment/storage khi có provider test hợp lệ; thiếu môi trường được ghi là chưa xác minh, không pass. Không dùng DB development để hoàn tất nghiệm thu.
- [ ] Test FE `performance-audit-doc.test.ts` đang fail do tài liệu người dùng đã xóa: ghi rõ baseline này, không sửa/xóa test hay khôi phục tài liệu trong giai đoạn cấu trúc. Những lỗi mới phải được xử lý; báo riêng lỗi nền còn tồn tại.
- [ ] Ghi báo cáo lệnh, exit code và phạm vi chưa chạy trong `docs/testing/test-boundaries-verification.md`. Không chép secret, cookie hoặc raw provider response.
- [ ] Commit riêng: `chore: enforce architecture boundaries and document test ownership`.

## Tự rà soát và bàn giao

Kế hoạch bao phủ toàn bộ giai đoạn 1 đã mở rộng Playwright của spec: cấu trúc gốc, test owner, dependency support, cấu hình và scripts. Năm rủi ro ở Review Focus đều có bước kiểm chứng. Các giai đoạn 2–5 được hoãn có chủ đích, không được báo hoàn thành cùng giai đoạn 1.

Trước thực thi, đọc spec và kế hoạch, chọn cách thực thi với người dùng rồi tạo môi trường làm việc cô lập theo skill worktree. Không đưa các file bị xóa có sẵn vào commit refactor. Plan này không cho phép chạy provider/DB production hoặc thay schema.
