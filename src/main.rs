use ratatui::{
    crossterm::event::{self, Event, KeyCode::*, KeyEvent},
    layout::{Constraint, Layout},
    style::{Color, Modifier, Style},
    widgets::{Block, List, ListItem, ListState, Paragraph},
    DefaultTerminal, Frame,
};

struct Todo {
    text: String,
    done: bool,
}

enum Mode {
    Normal,
    Editing,
}

struct App {
    todos: Vec<Todo>,
    list_state: ListState,
    mode: Mode,
    input: String,
    exit: bool,
}

impl App {
    fn new() -> Self {
        let todos = vec![
            Todo { text: "Learn ratatui".into(), done: false },
            Todo { text: "Build a todo app".into(), done: false },
        ];
        let mut list_state = ListState::default();
        list_state.select(Some(0));
        Self { todos, list_state, mode: Mode::Normal, input: String::new(), exit: false }
    }

    fn handle_key(&mut self, key: KeyEvent) {
        match self.mode {
            Mode::Normal => match key.code {
                Char('q') => self.exit = true,
                Char('a') => self.mode = Mode::Editing,
                Down | Char('j') => self.list_state.select_next(),
                Up | Char('k') => self.list_state.select_previous(),
                Char(' ') | Enter => {
                    if let Some(i) = self.list_state.selected() {
                        self.todos[i].done = !self.todos[i].done;
                    }
                }
                Char('d') => {
                    if let Some(i) = self.list_state.selected() {
                        self.todos.remove(i);
                        if self.todos.is_empty() {
                            self.list_state.select(None);
                        } else if i >= self.todos.len() {
                            self.list_state.select(Some(self.todos.len() - 1));
                        }
                    }
                }
                _ => {}
            },
            Mode::Editing => match key.code {
                Enter => {
                    if !self.input.trim().is_empty() {
                        self.todos.push(Todo { text: self.input.trim().to_string(), done: false });
                        if self.list_state.selected().is_none() {
                            self.list_state.select(Some(0));
                        }
                    }
                    self.input.clear();
                    self.mode = Mode::Normal;
                }
                Esc => {
                    self.input.clear();
                    self.mode = Mode::Normal;
                }
                Char(c) => self.input.push(c),
                Backspace => {
                    self.input.pop();
                }
                _ => {}
            },
        }
    }

    fn draw(&mut self, frame: &mut Frame) {
        let constraints = match self.mode {
            Mode::Normal => vec![Constraint::Min(0)],
            Mode::Editing => vec![Constraint::Min(0), Constraint::Length(3)],
        };
        let areas = Layout::vertical(constraints).split(frame.area());

        let items: Vec<ListItem> = self
            .todos
            .iter()
            .map(|todo| {
                let prefix = if todo.done { "[x] " } else { "[ ] " };
                ListItem::new(format!("{prefix}{}", todo.text))
            })
            .collect();

        let list = List::new(items)
            .block(Block::bordered().title("Todo (a: add, space: toggle, d: delete, q: quit)"))
            .highlight_style(
                Style::new().fg(Color::Black).bg(Color::Yellow).add_modifier(Modifier::BOLD),
            )
            .highlight_symbol("➜ ");

        frame.render_stateful_widget(list, areas[0], &mut self.list_state);

        if let Mode::Editing = self.mode {
            let input = Paragraph::new(self.input.as_str())
                .block(Block::bordered().title("New todo (Enter: save, Esc: cancel)"));
            frame.render_widget(input, areas[1]);
        }
    }
}

fn main() -> std::io::Result<()> {
    let mut terminal = ratatui::init();
    let result = run(&mut terminal);
    ratatui::restore();
    result
}

fn run(terminal: &mut DefaultTerminal) -> std::io::Result<()> {
    let mut app = App::new();
    while !app.exit {
        terminal.draw(|frame| app.draw(frame))?;
        if let Event::Key(key) = event::read()? {
            app.handle_key(key);
        }
    }
    Ok(())
}