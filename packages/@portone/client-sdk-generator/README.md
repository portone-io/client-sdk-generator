# client-sdk-generator

YAML 스키마 파일을 기반으로 다양한 환경의 포트원 SDK 코드를 자동 생성하는 도구입니다.

### 설치

```sh
# 설치
pnpm add -D -E @portone/client-sdk-generator

# TypeScript 코드 생성
pnpm portone-client-sdk-generator generate --schema ./client-sdk.yml --generator typescript ./output

# Dart 코드 생성
pnpm portone-client-sdk-generator generate --schema ./client-sdk.yml --generator dart ./output

# Kotlin 코드 생성 (Android SDK)
pnpm portone-client-sdk-generator generate --schema ./client-sdk.yml --generator kotlin ./output
```

### SDK 버전과 공용 모델

스키마의 `sdkVersion`으로 V1과 V2를 선택합니다. 생략하면 기존 스키마와 호환되도록 `v2`를 사용합니다.
`--generator`에는 `typescript`, `dart`, `kotlin`, `swift` 중 하나를 지정합니다.
TypeScript에서 V1은 모델과 상수를 생성하고 V2는 로더와 메서드도 생성합니다.

```yaml
sdkVersion: v1
flags: {}
resources:
  request:
    PaymentRequest:
      type: object
      properties:
        shippingAddress:
          type: resourceRef
          $ref: './browser-sdk.yml#/resources/entity/Address'
          optional: true
methods: {}
```

V1은 같은 디렉터리에 있는 V2 스키마의 엔티티를 참조할 수 있습니다.
참조는 입력 스키마를 기준으로 해석하며 대상 파일, 버전, 리소스 경로를 확인합니다.
V2 모델은 기존 SDK에서 가져오므로 V1과 V2 생성 디렉터리를 분리합니다.

| 언어 | V1 모델 위치 | V2 참조 |
| --- | --- | --- |
| TypeScript | 지정한 출력 경로 | `@portone/browser-sdk/v2`의 `Entity` |
| Dart | `lib/v1/model` | `package:portone_flutter/v2/model` |
| Kotlin | `io.portone.sdk.android.v1.type` | `io.portone.sdk.android.type` |
| Swift | 동일 모듈 내 `V1` 접두사가 붙은 타입 | 기존 V2 모델과 `JSONValue` |

V1에서 문자열과 문자열 배열처럼 여러 형태의 값을 받는 필드는 별도 `union` 리소스로 정의합니다.
네이티브 모델은 선택한 값을 감싸는 타입을 만들고 직렬화 시 원래 값을 전송합니다.
선택 필드의 `string | null`은 네이티브에서 nullable 문자열로 생성합니다.

### 숫자 타입

| 스키마 | TypeScript | Kotlin | Swift | Dart |
| --- | --- | --- | --- | --- |
| `integer` | `number` | `Long` | `Int` | `int` |
| `number` | `number` | `Double` | `Double` | `double` |

`number`는 정수와 소수를 모두 허용합니다. 이진 부동소수점으로 표현하므로 일부 소수와 큰 정수는 반올림될 수 있습니다.
통화의 최소 단위로 정수 금액을 받는 필드에는 기존 `integer`를 사용합니다.
V1에서 문자열 형식까지 허용하는 경우 `string`과 `number`를 별도 `union` 리소스로 묶어 참조합니다.

### JSON 값

객체만 받는 기존 필드에는 `json`을 유지합니다. 객체, 배열, 문자열, 숫자, 불리언, null을 모두 받을 수 있는 필드는 `jsonValue`로 선언합니다.

| 스키마 | TypeScript | Kotlin | Swift | Dart |
| --- | --- | --- | --- | --- |
| `json` | `Record<string, any>` | `Map<String, Any?>` | `JSONValue` | `Object` |
| `jsonValue` | `JsonValue` | `JsonValue` | `JSONValue` | `Object?` |

`optional: true`는 필드 자체가 생략될 수 있음을 뜻합니다. TypeScript에서는 생략된 값이 `undefined`이고 Kotlin에서는 명시적인 JSON null을 `JsonValue.Null`로 표현합니다.
Swift와 Dart의 선택 필드는 역직렬화할 때 생략과 null을 각각 `nil`과 `null`로 처리합니다.

### Union 항목 이름

`union.types`의 각 항목에 `alias`를 지정하면 Kotlin, Swift, Dart에서 해당 이름을 사용합니다.
기본형과 `resourceRef`를 사용하는 union 모두 지원합니다. 생략한 항목은 기존 이름을 유지합니다.

```yaml
Amount:
  type: union
  types:
    - type: string
      alias: Text
    - type: number
      alias: Numeric
```

예를 들어 `"14.20"`을 Kotlin에서는 `Amount.Text("14.20")`, Swift에서는 `.Text("14.20")`,
Dart에서는 `AmountText("14.20")`으로 표현합니다. JSON 값은 `"14.20"`으로 유지되고
TypeScript에서는 `string | number`로 생성됩니다.

### 개발 워크플로우

```sh
# schema.json 재생성
cargo run -p client_sdk_schema --bin generate_schema

# 테스트 실행
cargo test --workspace

# CLI 사용
cargo run -p client_sdk_generator
```

### 지원 언어

- **TypeScript**: 브라우저용 포트원 SDK
- **Dart**: Flutter용 포트원 SDK
- **Kotlin**: Android용 포트원 SDK
- **Swift**: iOS용 포트원 SDK

이 프로젝트는 [GNU Affero General Public License v3.0] 또는 그 이후 버전에 따라 라이센스가 부여됩니다. 자세한 내용은 [COPYRIGHT] 파일을 참고하세요.

[GNU Affero General Public License v3.0]: LICENSE
[COPYRIGHT]: COPYRIGHT
