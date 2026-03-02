# VelocityPay

Instant payments platform demonstrating how a modern bank processes
real-time money transfers — from the moment a customer taps "Send" to the
funds landing in the recipient's account.

## Business Problem

A customer opens their banking app and sends $50 to a friend. The system
must:

1. Accept the request instantly and return a payment ID
2. Validate the customer's identity, account ownership, and spending limits
3. Score the transaction for fraud and risk in real time
4. Post ledger entries transactionally — money in, money out
5. Provide live status visibility so the customer always knows where their
   payment stands

All of this happens in under a second.

## System Design

```
  Mobile App
      │
      ▼
┌──────────────┐
│ Payments API │  ← HTTP — accepts request, returns 202 + payment_id
│   (edge)     │     no downstream calls in the request path
└──────┬───────┘
       │ publishes PaymentRequested
       ▼
┌──────────────────┐       gRPC        ┌─────────────┐
│    Payment       │ ◄───────────────► │ Risk Engine  │
│  Orchestrator    │                   │  (scoring)   │
│  (async core)    │       HTTP        └─────────────┘
│                  │ ◄───────────────► ┌─────────────────────┐
└──────┬───────────┘                   │ Customer Profile     │
       │                               │  (limits, KYC, accts)│
       │ publishes PaymentStatusChanged └─────────────────────┘
       ▼
   ┌────────┐
   │Spanner │  ← transactional ledger writes
   └────────┘
```

## Features

- **Fast edge, async core** — the API returns immediately; heavy
  processing happens asynchronously via event-driven orchestration
- **Event-driven workflow** — services communicate through Pub/Sub events,
  keeping them decoupled and independently deployable
- **Real-time risk scoring** — every payment is evaluated for fraud before
  posting, using a low-latency gRPC contract
- **Customer entitlement checks** — account ownership, daily limits, and
  KYC flags are validated before any money moves
- **Transactional consistency** — ledger debits and credits are written
  atomically in Cloud Spanner; partial updates cannot occur
- **Idempotent processing** — duplicate requests and Pub/Sub redeliveries
  are handled safely without double-posting
- **Full observability** — distributed tracing follows a payment from
  initiation to settlement across every service boundary

## Payment Lifecycle

```
RECEIVED → PROCESSING → POSTED
                      → REJECTED
                      → REVIEW_REQUIRED
```

## Failure Scenarios

- Spending limit exceeded → rejected with reason code
- Risk engine flags fraud → rejected or escalated to review
- Duplicate payment request → idempotent, returns existing payment ID
- Pub/Sub redelivery → safe replay, no double-posting
- Downstream service temporarily unavailable → retry with backoff

## Tech Stack

- **Language:** Rust (Tokio async runtime)
- **Protocols:** HTTP (Axum), gRPC (Tonic), Pub/Sub
- **Database:** Google Cloud Spanner
- **Observability:** OpenTelemetry → Jaeger + Prometheus + Grafana
- **Infrastructure:** Docker Compose with GCP emulators
