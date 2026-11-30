# GitHub Issues

Задачи и PRD хранятся в GitHub Issues репозитория
`bdpst/Quick-Remote-Toolkit-App`. Работайте через `gh` из корня клона.

- Найти задачи — `gh issue list` с фильтрами по состоянию и меткам.
- Прочитать задачу — `gh issue view <номер> --comments`.
- Создать задачу — `gh issue create --title "..." --body-file <файл>`.
- Добавить комментарий — `gh issue comment <номер> --body-file <файл>`.
- Изменить метки — `gh issue edit <номер> --add-label <метка>` или `--remove-label <метка>`.
- Закрыть задачу — `gh issue close <номер>`.

**PRs as a request surface: no.**
