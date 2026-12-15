# @portone/client-sdk-generator

## 0.7.0

### Minor Changes

- [`b015cee`](https://github.com/portone-io/client-sdk-generator/commit/b015ceee64b5968b824d7071f0d3706fc10ed8c5) Thanks [@CirnoV](https://github.com/CirnoV)! - 객체, 배열, 문자열, 숫자, 불리언, null을 표현하는 `jsonValue` 타입을 TypeScript, Kotlin, Swift, Dart 생성기에 추가합니다.

## 0.6.0

### Minor Changes

- [`5b9c1f6`](https://github.com/portone-io/client-sdk-generator/commit/5b9c1f6c7e599353381237ba049a58589536729d) Thanks [@CirnoV](https://github.com/CirnoV)! - 정수와 소수를 모두 허용하는 `number` 타입을 추가합니다. TypeScript에서는 `number`, Kotlin과 Swift에서는 `Double`, Dart에서는 `double`로 생성합니다. 기존 `integer`의 매핑은 유지합니다.

- [`c6f96a6`](https://github.com/portone-io/client-sdk-generator/commit/c6f96a63073fceb011862c273934b663144ec5f2) Thanks [@CirnoV](https://github.com/CirnoV)! - `union.types` 항목에 `alias`를 지정해 Kotlin, Swift, Dart에서 생성되는 각 항목의 이름을 설정할 수 있습니다. JSON 값과 TypeScript 타입은 유지됩니다.

## 0.5.0

### Minor Changes

- [#65](https://github.com/portone-io/client-sdk-generator/pull/65) [`b97af93`](https://github.com/portone-io/client-sdk-generator/commit/b97af93bb6ca658ee707c2b7a4dd7e23e796e5a3) Thanks [@CirnoV](https://github.com/CirnoV)! - 스키마의 `sdkVersion`으로 V1과 V2를 선택하고 TypeScript, Dart, Kotlin, Swift에서 V1 모델을 생성할 수 있습니다. V1의 `resourceRef`로 V2 스키마의 엔티티를 참조할 수 있습니다. 버전을 생략하면 기존과 같이 V2를 생성합니다.

### Patch Changes

- [#58](https://github.com/portone-io/client-sdk-generator/pull/58) [`64d1f5f`](https://github.com/portone-io/client-sdk-generator/commit/64d1f5fecd7c4cf3029856a146d94a83975811cc) Thanks [@CirnoV](https://github.com/CirnoV)! - npm(npx)으로 설치했을 때 Linux, macOS에서 CLI 실행이 실패하던 문제 수정

## 0.4.1

### Patch Changes

- [#55](https://github.com/portone-io/client-sdk-generator/pull/55) [`a5219e0`](https://github.com/portone-io/client-sdk-generator/commit/a5219e0d4a87ed6b1d1ed83ed5fed45ea92413e3) Thanks [@CirnoV](https://github.com/CirnoV)! - \[Dart, Kotlin, Swift\] request 필드에 인라인으로 정의된, 이름 있는 객체 참조 union의 모델을 생성하도록 수정

## 0.4.0

### Minor Changes

- [`3c7f89d`](https://github.com/portone-io/client-sdk-generator/commit/3c7f89dbdc009957b514d0f0259976d3c6e262df) Thanks [@CirnoV](https://github.com/CirnoV)! - Dart 코드젠 재작성

- [#35](https://github.com/portone-io/client-sdk-generator/pull/35) [`f48f216`](https://github.com/portone-io/client-sdk-generator/commit/f48f2163a7c8e21313c89d44deb1efc8d69e1df2) Thanks [@CirnoV](https://github.com/CirnoV)! - Swift 코드젠 작성

## 0.3.0

### Minor Changes

- [#31](https://github.com/portone-io/client-sdk-generator/pull/31) [`aa81760`](https://github.com/portone-io/client-sdk-generator/commit/aa81760027fa99cd9a00368b175c9fbbc216ffc4) Thanks [@CirnoV](https://github.com/CirnoV)! - Kotlin (Android) 코드젠 구현

## 0.2.0

### Minor Changes

- [#28](https://github.com/portone-io/client-sdk-generator/pull/28) [`95736fe`](https://github.com/portone-io/client-sdk-generator/commit/95736fe602a61f6fb59d33d7967c923598f84233) Thanks [@CirnoV](https://github.com/CirnoV)! - PG별 조건부 렌더링을 범용 플래그 시스템으로 개선

## 0.1.4

### Patch Changes

- [#23](https://github.com/portone-io/client-sdk-generator/pull/23) [`6c20637`](https://github.com/portone-io/client-sdk-generator/commit/6c2063749d786661a14662cc2ef4b8c81c09c671) Thanks [@CirnoV](https://github.com/CirnoV)! - \[TypeScript\] Array 타입이 Tuple 형태로 생성되는 문제 해결

## 0.1.3

### Patch Changes

- [#21](https://github.com/portone-io/client-sdk-generator/pull/21) [`23c20c4`](https://github.com/portone-io/client-sdk-generator/commit/23c20c4af341bfd8f4f4f75810764b70cbad400b) Thanks [@CirnoV](https://github.com/CirnoV)! - Enum 타입이 prefix가 있는 값과 없는 값을 모두 허용하도록 개선

  - Enum 타입 정의가 이제 두 가지 형태의 값을 모두 받을 수 있습니다
    - prefix 없는 값: `'CARD'`
    - prefix 있는 값: `'PG_CARD'` (value_prefix가 'PG'인 경우)

## 0.1.2

### Patch Changes

- [`b6af13a`](https://github.com/portone-io/client-sdk-generator/commit/b6af13ad35a4ca486144caaaa0a2ae4fa89b324a) Thanks [@CirnoV](https://github.com/CirnoV)! - Enum 타입 파라미터를 참조하는 referenceRef 생성 시, 항상 ImportEntry의 `is\_type\_only` 를 false로 함

## 0.1.1

### Patch Changes

- [#18](https://github.com/portone-io/client-sdk-generator/pull/18) [`0ecc4bb`](https://github.com/portone-io/client-sdk-generator/commit/0ecc4bbe81d0af6d3610ecec12cd34a8f937aa4d) Thanks [@CirnoV](https://github.com/CirnoV)! - ResourceRef 타입인 Named Parameter가 enum 타입을 가리킬 때 const 선언을 같이 생성하도록 수정

- [#18](https://github.com/portone-io/client-sdk-generator/pull/18) [`0ecc4bb`](https://github.com/portone-io/client-sdk-generator/commit/0ecc4bbe81d0af6d3610ecec12cd34a8f937aa4d) Thanks [@CirnoV](https://github.com/CirnoV)! - TypeScript 코드 파싱 오류 메시지 개선

## 0.1.0

### Minor Changes

- [#17](https://github.com/portone-io/client-sdk-generator/pull/17) [`583e10f`](https://github.com/portone-io/client-sdk-generator/commit/583e10fbd11cee32a4f8f2dda28e7a1d94e6aeb0) Thanks [@CirnoV](https://github.com/CirnoV)! - - 모든 TypeScript 파일 생성 시 생성된 파일임을 알려주는 헤더 주석 추가
