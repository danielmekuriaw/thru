# Research Workflow Example

Goal: preserve conclusions, caveats, and open questions across research chats.

## Flow

```bash
thru init llm-eval-notes --profile research
thru add goal "Compare evaluation strategies for model quality"
thru handoff --style research

# paste into research assistant and copy response
thru paste --source perplexity
thru responses --last 5
thru explain <candidate-or-state-id>
thru handoff --minimal
```

## Expected outcome

- evolving research memory without bloated chat history
- clear open questions and caveats
- compact handoff for continuation in any tool
