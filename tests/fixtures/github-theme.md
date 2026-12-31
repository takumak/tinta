# The GitHub themes

Pick **GitHub** or **GitHub Dark** (press `T`) and this page is drawn as
github.com draws a Markdown file: text in Segoe UI at 16px on lines of 24px,
with *italic*, ***both***, ~~struck~~ words, <mark>marked words</mark>,
`inline code`, a [link](https://example.com) and a footnote[^note]. The column
stops at 1012px, so a wide window keeps its margins.

## Lists and tasks

- A bullet, with a long line that goes on past the first row so the wrapped text can be seen to hang under the words and not under the marker
  - A nested bullet
    - And one more level
- [x] A task that is done
- [ ] A task still open

1. A numbered step
2. And the next

> A quote, in the muted ink behind a grey bar, with *emphasis* and a `code span`.
>
> > A quote inside it.

> [!NOTE]
> A note: a bar of its colour and no ground under it.

> [!TIP]
> A tip.

> [!IMPORTANT]
> Important.

> [!WARNING]
> A warning, with a [link](https://example.com).

> [!CAUTION]
> Caution.

### A table

| Theme | Kind | Mood |
|:------|:----:|-----:|
| GitHub | light | plain |
| GitHub Dark | dark | plain |
| **Bold cell** | `code` | [link](https://example.com) |
| Fourth row | striped | ~~old~~ |

#### Code

```cpp
// A comment that explains
class Oracle {
public:
    int answer(const std::string& question) {
        if (question.empty()) return 0;
        return 42 + static_cast<int>(question.size());
    }
    const char* name = "deep thought";
};
```

##### A fifth level

###### A sixth level

---

Text after the rule.

[^note]: The footnote itself.
