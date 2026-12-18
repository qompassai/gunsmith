# Reference Module — Tiger Style for GraphQL

Detail file for `TIGER_STYLE_GRAPHQL.md` §31. Open when writing or reviewing
a schema and a worked example is wanted: a complete small device-registry
API exercising the guide's rules, with its validated example operation.

The reference is a complete small API: a device registry with bounded
cursor pagination, deliberate nullability, one mutation with its
failure modelled as data, and one deprecated field mid-lifecycle.
The guide's rules are exercised and annotated. It validates against the
October 2021 specification with the reference implementation
(`buildSchema` + `validate`); the example operation below is part of
the reference and is validated with it.

Design notes, against the sections: pagination follows §5 (default 50,
maximum 200, stated in the description and enforced by the server);
`firmwareVersion` is nullable because devices report it asynchronously
(§8 — "usually there" is nullable); `lastError` is the device's own
report, while operation failures ride in `errors` and payload errors
(§7); `name` on `Device` is deprecated in favour of `displayName`
(§14); `id` is `ID` (§9); timestamps are an RFC 3339 scalar whose
serialisation is stated (§10).

```graphql
"""
A registry of managed devices. All list fields are paginated and
bounded; see each field's description for its ceiling.
"""
schema {
  query: Query
  mutation: Mutation
}

"""
An RFC 3339 date-time in UTC, serialised as a string such as
"2026-10-17T06:00:00Z". Parsing rejects offsets other than Z.
"""
scalar DateTime

"A managed device. Identity is the opaque `id`; never a database key."
type Device {
  id: ID!
  "Human-facing label, set by the operator. Always present."
  displayName: String!
  "Use displayName. Kept for one release cycle for legacy clients."
  name: String @deprecated(reason: "Use displayName; removal after 2027-01-01.")
  "Lifecycle state of the device."
  status: DeviceStatus!
  """
  Firmware version reported by the device, or null until the device
  first reports. Absence is a normal state, not an error.
  """
  firmwareVersion: String
  "When the device was enrolled. Always recorded at enrolment."
  enrolledAt: DateTime!
  "The most recent error the device itself reported, if any."
  lastError: DeviceError
}

"An error reported by a device about itself."
type DeviceError {
  "Stable machine-readable code from the device error registry."
  code: String!
  "Human-readable detail, safe to show to operators."
  message: String!
  "When the device reported the error."
  reportedAt: DateTime!
}

enum DeviceStatus {
  PROVISIONING
  ACTIVE
  SUSPENDED
  RETIRED
}

"One page of devices."
type DeviceConnection {
  edges: [DeviceEdge!]!
  pageInfo: PageInfo!
  "Exact count of devices matching the filter."
  totalCount: Int!
}

type DeviceEdge {
  "Opaque cursor; pass back as `after`. Do not parse or construct."
  cursor: String!
  node: Device!
}

type PageInfo {
  hasNextPage: Boolean!
  hasPreviousPage: Boolean!
  startCursor: String
  endCursor: String
}

type Query {
  "One device by id, or null when no such device is visible to the caller."
  device(id: ID!): Device
  """
  Devices visible to the caller, in enrolment order.
  Page size: default 50, maximum 200; a larger `first` is rejected
  with a BAD_USER_INPUT error.
  """
  devices(
    first: Int = 50
    after: String
    status: DeviceStatus
  ): DeviceConnection!
}

"Input for renaming a device. Absent fields are left unchanged."
input RenameDeviceInput {
  "The device to rename."
  id: ID!
  "New display name, 1 to 80 characters."
  displayName: String!
  "Version the caller based this change on, for optimistic concurrency."
  expectedVersion: Int!
  "Caller-generated key making retries of this mutation safe for 24 hours."
  idempotencyKey: String!
}

type RenameDevicePayload {
  "The renamed device, or null when `errors` is non-empty."
  device: Device
  "Domain failures the caller can act on; empty on success."
  errors: [MutationError!]!
}

type MutationError {
  "Stable code: VALIDATION, NOT_FOUND, or CONFLICT."
  code: String!
  "Human-readable detail."
  message: String!
  "The input field the error belongs to, if any."
  field: String
}

type Mutation {
  """
  Rename one device. All-or-nothing: on any error the device is
  unchanged. A version mismatch returns a CONFLICT payload error.
  """
  renameDevice(input: RenameDeviceInput!): RenameDevicePayload!
}
```

The validated example operation:

```graphql
# Owner: device-console client. Caller: operator UI.
query GetDevicePage($first: Int = 50, $after: String) {
  devices(first: $first, after: $after, status: ACTIVE) {
    edges {
      cursor
      node {
        id
        displayName
        firmwareVersion
      }
    }
    pageInfo {
      hasNextPage
      endCursor
    }
    totalCount
  }
}
```
