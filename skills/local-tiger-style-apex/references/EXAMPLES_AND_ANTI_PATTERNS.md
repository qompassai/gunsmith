# Tiger Style Apex — Anti-Patterns and Reference Module

Detail file for `TIGER_STYLE_APEX.md`. Open when reviewing against the
avoid/prefer table or copying the worked bulk service and its test.

## Anti-Patterns

| Avoid | Prefer |
| --- | --- |
| SOQL or DML inside a `for` loop | Collect keys, query once into a `Map`, write once in bulk |
| One trigger per developer/feature on the same object | One trigger per object, dispatching to one handler |
| Logic in the trigger body | Dispatch-only trigger; handler routes; services work |
| `without sharing` because a query "needs everything" | `with sharing` by default; a named, commented system-mode exception |
| String-concatenated SOQL with request input | Bind variables and `Database.queryWithBinds`; allow-listed identifiers |
| `SomeObject__c record = [SELECT ... WHERE ...]` as a lookup | Query into a `List`, handle 0 / 1 / many explicitly |
| Plain `insert`/`update` statements on a bulk path | `Database` methods with `allOrNone = false` and inspected results |
| Callout per record inside a loop | One batched callout, or an async handoff after commit |
| `@future` for new async work | Queueable: job Id, chaining, finalizer, complex parameters |
| Unbounded Queueable chain ("until no rows remain") | Depth-capped chain with a named maximum and a data exit |
| A static `Boolean` as the recursion guard | Per-transaction `Set<Id>` of processed records |
| `SeeAllData=true` "just for this one test" | Factory-built data in `@TestSetup`; the exception never lands |
| A test with no assertions | `Assert` calls that state the postcondition |
| Catching `Exception` and logging to "handle" a failure | Classify, record, rethrow or convert to a defined failure result |
| Credentials or endpoints hardcoded in a class | Named Credentials; non-secret configuration in custom metadata |

## Reference Module

The reference escalates high-priority Cases owned by a queue, in bulk,
inside a declared budget: at most **200 records**, **one SOQL query**, and
**one DML statement** per transaction, with per-record outcomes returned to
the caller. It runs `with sharing`, reads and writes in user mode, and
checks the query budget before spending it. Partial failure is data in the
return value, not an exception and not a silent skip.

Time is O(n) in the selected records, n <= 200. Heap use is proportional to
the selected fields of at most 200 records plus the result lists — far
inside the 10 MB synchronous heap budget (§5).

```apex
/**
 * Escalates high-priority Cases owned by a support queue.
 *
 * Security contract: `with sharing`; the query and the update run in
 * user mode, so the running user's CRUD, FLS, and sharing rules apply.
 * Governor contract: one SOQL query, one DML statement, at most
 * MAX_CASES_PER_RUN records per transaction.
 * Failure contract: invalid input throws; per-record DML failures are
 * returned in the result, never swallowed.
 */
public with sharing class CaseEscalationService {
    public class EscalationException extends Exception {
    }

    private static final Integer MAX_CASES_PER_RUN = 200;
    // Conservative floor: the synchronous budget. Async callers get the
    // same ceiling rather than a second, larger policy to audit.
    private static final Integer QUERY_BUDGET_MAX = 100;

    public class EscalationResult {
        public Integer escalatedCount = 0;
        public List<String> failureMessages = new List<String>();
    }

    public static EscalationResult escalateHighPriority(Id queueId) {
        if (queueId == null) {
            throw new EscalationException('queueId is required');
        }
        if (Limits.getQueries() >= QUERY_BUDGET_MAX) {
            throw new EscalationException(
                'SOQL budget exhausted before the escalation query');
        }
        List<Case> openCases = [
            SELECT Id, Status, Priority
            FROM Case
            WHERE OwnerId = :queueId
                AND Priority = 'High'
                AND Status != 'Closed'
            WITH USER_MODE
            ORDER BY CreatedDate ASC, Id ASC
            LIMIT :MAX_CASES_PER_RUN
        ];
        EscalationResult result = new EscalationResult();
        if (openCases.isEmpty()) {
            return result;
        }
        for (Case currentCase : openCases) {
            currentCase.Status = 'Escalated';
        }
        Database.SaveResult[] outcomes = Database.update(
            openCases, false, AccessLevel.USER_MODE);
        for (Database.SaveResult outcome : outcomes) {
            if (outcome.isSuccess()) {
                result.escalatedCount++;
            } else {
                result.failureMessages.add(
                    outcome.getErrors()[0].getMessage());
            }
        }
        return result;
    }
}
```

The matching test class builds its own data in `@TestSetup`, tests
at the 200-record chunk boundary, and includes the adversarial case
(missing input rejected). It is deliberately small; a production suite
adds the unauthorized-user and partial-failure cases from §28.

```apex
@IsTest
private class CaseEscalationServiceTest {
    private static final String QUEUE_NAME = 'Escalation Queue';

    @TestSetup
    static void makeData() {
        Group caseQueue = new Group(Name = QUEUE_NAME, Type = 'Queue');
        insert caseQueue;
        List<Case> casesToInsert = new List<Case>();
        for (Integer i = 0; i < 200; i++) {
            casesToInsert.add(new Case(
                Subject = 'Bulk case ' + i,
                Priority = 'High',
                Status = 'New',
                OwnerId = caseQueue.Id));
        }
        insert casesToInsert;
    }

    @IsTest
    static void escalatesBulkAtChunkBoundary() {
        List<Group> queues = [
            SELECT Id FROM Group
            WHERE Type = 'Queue' AND Name = :QUEUE_NAME
        ];
        Assert.areEqual(1, queues.size());
        Group caseQueue = queues[0];
        Test.startTest();
        CaseEscalationService.EscalationResult result =
            CaseEscalationService.escalateHighPriority(caseQueue.Id);
        Test.stopTest();

        Assert.areEqual(200, result.escalatedCount);
        Assert.areEqual(0, result.failureMessages.size());
        Assert.areEqual(200, [
            SELECT COUNT() FROM Case WHERE Status = 'Escalated'
        ]);
    }

    @IsTest
    static void rejectsMissingQueue() {
        Test.startTest();
        try {
            CaseEscalationService.escalateHighPriority(null);
            Assert.fail('Expected EscalationException for a null queueId');
        } catch (CaseEscalationService.EscalationException expected) {
            Assert.isTrue(expected.getMessage().contains('required'));
        }
        Test.stopTest();
    }
}
```

This is a teaching module for the contract, budget, and security posture —
not a claim to implement the trigger, async, or integration policies
described elsewhere in this guide.

