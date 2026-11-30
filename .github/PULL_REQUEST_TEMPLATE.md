---
name: Pull Request
title: ''
body:
  - type: markdown
    attributes:
      value: '## Summary of Changes'
  - type: textarea
    id: summary
    attributes:
      label: Summary
      description: Provide a brief summary of your changes
      placeholder: A clear and concise description of what you've done and why.
    validations:
      required: true
  - type: markdown
    attributes:
      value: '## Issue Fixed'
  - type: dropdown
    id: issues
    attributes:
      label: Issues
      description: Select the issue this PR addresses
      options:
        - '#0'
        - 'None'
    validations:
      required: true
  - type: checkboxes
    id: checklists
    attributes:
      label: Checklist
      description: Please ensure you complete all applicable items
      options:
        - label: '[ ] Ran cargo test'
          required: true
        - label: '[ ] Ran cargo fmt'
          required: true
        - label: '[ ] Updated documentation if applicable'
          required: false
        - label: '[ ] Added tests if applicable'
          required: false
  - type: markdown
    attributes:
      value: '## Additional Information'
  - type: textarea
    id: additional
    attributes:
      label: Additional Information
      description: Any additional context, screenshots, or comments
      placeholder: Add any other information about the changes here
    validations:
      required: false
---