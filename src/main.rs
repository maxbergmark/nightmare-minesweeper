use iced::Font;
use iced::time::Instant;
use iced::{
    Alignment, Border, Color, Length, Subscription, Task, Widget, color,
    widget::{
        Column, Row, button, center, column, container, mouse_area, progress_bar, responsive, row,
        space, svg, text,
    },
};
use std::time::Duration;

use crate::{
    colors::{SLATE_800, SLATE_900, SLATE_950},
    game::{Cell, Game, Index},
};

mod colors;
mod game;

fn main() -> iced::Result {
    iced::application(App::boot, App::update, App::view)
        .window_size((1200, 1200))
        .subscription(|app| app.subscription())
        .run()
}

struct App {
    state: AppState,
}

enum AppState {
    Menu,
    Game(Game),
    Win,
    Loss,
}

#[derive(Clone)]
enum Message {
    Menu(MenuMessage),
    Game(GameMessage),
    Restart,
}

#[derive(Clone)]
enum MenuMessage {
    StartGame(i32, i32, i32, Duration),
}

#[derive(Clone)]
enum GameMessage {
    Click(Index),
    Mark(Index),
    Tick,
    Exit,
}

const BOMB: &[u8] = include_bytes!("../assets/bomb_filled.svg");
const FLAG: &[u8] = include_bytes!("../assets/flag_filled.svg");

const FONT_BOLD: Font = Font {
    family: iced::font::Family::Name("Fira Sans"),
    weight: iced::font::Weight::Bold,
    stretch: iced::font::Stretch::Normal,
    style: iced::font::Style::Normal,
};

impl App {
    fn boot() -> Self {
        Self {
            state: AppState::Menu,
        }
    }

    fn update(&mut self, message: Message) -> Task<Message> {
        match (message, &mut self.state) {
            (Message::Game(m), AppState::Game(game)) => match m {
                GameMessage::Click(index) => {
                    if let Some(game_state) = game.click(index) {
                        match game_state {
                            game::GameState::Win => self.state = AppState::Win,
                            game::GameState::Playing => {}
                            game::GameState::Loss => self.state = AppState::Loss,
                        }
                    }
                }
                GameMessage::Mark(index) => {
                    if let Some(game_state) = game.mark(index) {
                        match game_state {
                            game::GameState::Win => self.state = AppState::Win,
                            game::GameState::Playing => {}
                            game::GameState::Loss => self.state = AppState::Loss,
                        }
                    }
                }
                GameMessage::Tick => {
                    if Instant::now() >= game.next_shuffle {
                        game.reshuffle();
                    }
                }
                GameMessage::Exit => self.state = AppState::Menu,
            },
            (Message::Menu(m), AppState::Menu) => match m {
                MenuMessage::StartGame(rows, cols, mines, base_redraw) => {
                    self.state = AppState::Game(Game::new(rows, cols, mines, base_redraw))
                }
            },
            (Message::Restart, _) => self.state = AppState::Menu,
            _ => {}
        }
        Task::none()
    }

    fn subscription(&self) -> Subscription<Message> {
        iced::time::every(Duration::from_millis(10))
            .map(|_| GameMessage::Tick)
            .map(Message::Game)
    }

    fn view(&self) -> impl Widget<Message> {
        container(match &self.state {
            AppState::Menu => self.menu_view().map(Message::Menu).boxed(),
            AppState::Game(game) => game.view().map(Message::Game).boxed(),
            AppState::Win => self.win_view().boxed(),
            AppState::Loss => self.loss_view().boxed(),
        })
        .center(Length::Fill)
        .style(|_| container::Style {
            text_color: Some(Color::WHITE),
            background: Some(SLATE_950.into()),
            ..Default::default()
        })
    }

    fn menu_view(&self) -> impl Widget<MenuMessage> {
        let easy = Duration::from_secs(15);
        let mid = Duration::from_secs(10);
        let hard = Duration::from_secs(5);
        container(
            column![
                text("NIGHTMARE MINESWEEPER").size(20),
                container(column![
                    text("How to play").font(FONT_BOLD), 
                    text("Plays like normal minesweeper, but with a twist. Whenever a cell is clicked, the entire board is regenerated. However, clicked cells remain clicked, and marked mines remain marked.\n\nLeft click to reveal a cell, right click to mark a mine. Incorrectly marking a cell as a mine instantly loses the game.")])
                    .padding(10)
                    .style(|_| container::Style {
                        background: Some(SLATE_900.into()),
                        border: Border {
                            color: Color::WHITE,
                            width: 1.0,
                            radius: 10.into()
                        },
                        ..Default::default()
                    }).width(400),
                    container(
                        column![
                            text("Choose difficulty").font(FONT_BOLD),
                row![
                    space().width(60),
                    container(text("15s")).center_x(100),
                    container(text("10s")).center_x(100),
                    container(text("5s")).center_x(100),
                ]
                .spacing(20),
                row![
                    container(text("10x10")).align_right(60),
                    Self::button("Novice", 10, 10, 10, easy),
                    Self::button("Apprentice", 10, 10, 10, mid),
                    Self::button("Intern", 10, 10, 10, hard),
                ]
                .align_y(Alignment::Center)
                .spacing(20),
                row![
                    container(text("20x20")).align_right(60),
                    Self::button("Normal", 20, 20, 60, easy),
                    Self::button("Medium", 20, 20, 60, mid),
                    Self::button("Hard", 20, 20, 60, hard),
                ]
                .align_y(Alignment::Center)
                .spacing(20),
                row![
                    container(text("40x40")).align_right(60),
                    Self::button("Dreadful", 40, 40, 200, easy),
                    Self::button("Expert", 40, 40, 200, mid),
                    Self::button("Nightmare", 40, 40, 200, hard),
                ]
                .align_y(Alignment::Center)
                .spacing(20)].align_x(Alignment::Center).spacing(20)).style(|_| container::Style {
                        background: Some(SLATE_900.into()),
                        border: Border {
                            color: Color::WHITE,
                            width: 1.0,
                            radius: 10.into()
                        },
                        ..Default::default()
                    }).center_y(250).center_x(500),
            ]
            .align_x(Alignment::Center)
            .spacing(20),
        )
        .center(Length::Fill)
    }

    fn button(
        name: &'static str,
        rows: i32,
        cols: i32,
        mines: i32,
        base_refresh: Duration,
    ) -> impl Widget<MenuMessage> {
        button(container(name).center_x(Length::Fill))
            .on_press(MenuMessage::StartGame(rows, cols, mines, base_refresh))
            .width(100)
    }

    fn win_view(&self) -> impl Widget<Message> {
        container(
            column![
                text("You win!"),
                button("Play again").on_press(Message::Restart)
            ]
            .spacing(20.0)
            .align_x(Alignment::Center),
        )
        .center(Length::Fill)
    }

    fn loss_view(&self) -> impl Widget<Message> {
        container(
            column![
                text("You lose!"),
                button("Play again").on_press(Message::Restart)
            ]
            .spacing(20.0)
            .align_x(Alignment::Center),
        )
        .center(Length::Fill)
    }
}

impl Game {
    fn view(&self) -> impl Widget<GameMessage> {
        container(
            container(
                column![
                    self.game_info_view(),
                    self.board_view(),
                    self.progress_bar()
                ]
                .spacing(20),
            )
            .center(Length::Fill)
            .padding(20)
            .style(|_| container::Style {
                background: Some(SLATE_900.into()),
                border: Border {
                    color: Color::WHITE,
                    width: 1.0,
                    radius: 20.into(),
                },
                ..Default::default()
            }),
        )
        .padding(20)
    }

    fn game_info_view(&self) -> impl Widget<GameMessage> {
        let elapsed = self.game_start.elapsed().as_secs_f32();
        let marked = self.marked().count();
        let mines = self.mines;
        container(
            row![
                container(text(format!("{elapsed:.1}s",)))
                    .padding(5)
                    .style(|_| container::Style {
                        background: Some(SLATE_800.into()),
                        border: Border {
                            color: Color::WHITE,
                            width: 1.0,
                            radius: 5.into()
                        },
                        ..Default::default()
                    })
                    .center_x(100),
                container(text(format!("{marked} / {mines}")))
                    .padding(5)
                    .style(|_| container::Style {
                        background: Some(SLATE_800.into()),
                        border: Border {
                            color: Color::WHITE,
                            width: 1.0,
                            radius: 5.into()
                        },
                        ..Default::default()
                    })
                    .center_x(100),
                button("Exit").on_press(GameMessage::Exit)
            ]
            .spacing(20),
        )
        .center_x(Length::Fill)
    }

    fn board_view(&self) -> impl Widget<GameMessage> {
        responsive(move |size| {
            let rows = self.rows().map(|row| {
                Row::from_iter(row.map(|(p, c)| c.view(p))).height(Length::FillPortion(1))
            });
            let min_size = size.height.min(size.width);

            let board = Column::from_iter(rows);
            container(container(board).center(min_size))
                .center(Length::Fill)
                .padding(10)
        })
    }

    fn progress_bar(&self) -> impl Widget<GameMessage> {
        let value = self.game_start.elapsed().as_secs_f32();
        let start = self
            .last_event
            .duration_since(self.game_start)
            .as_secs_f32();
        let next = self
            .next_shuffle
            .duration_since(self.game_start)
            .as_secs_f32();

        progress_bar(start..=next, value).length(Length::Fill)
    }
}

impl Cell {
    fn view(&self, index: Index) -> impl Widget<GameMessage> {
        let color = self.cell_color();
        container(
            mouse_area(
                container(self.inner())
                    .padding(1.0)
                    .width(Length::FillPortion(1))
                    .height(Length::Fill)
                    .style(move |_| container::Style {
                        background: Some(color.into()),
                        border: Border {
                            color: Color::BLACK,
                            width: 1.0,
                            radius: 0.0.into(),
                        },
                        ..Default::default()
                    }),
            )
            .on_press(GameMessage::Click(index))
            .on_right_press(GameMessage::Mark(index)),
        )
    }

    fn inner(&self) -> impl Widget<GameMessage> {
        let border_width = if self.clicked { 1.0 } else { 0.0 };
        let bomb = iced::widget::svg::Handle::from_memory(BOMB);
        let flag = iced::widget::svg::Handle::from_memory(FLAG);
        if self.revealed {
            container(match self.state {
                game::CellState::Mine => center(svg(bomb).width(20).height(20)).boxed(),
                game::CellState::Neighbor(n) => {
                    center(text(n.to_string()).color(Self::text_color(n))).boxed()
                }
                game::CellState::Empty => space().boxed(),
            })
            .center(Length::Fill)
            .style(move |_| container::Style {
                border: Border {
                    color: Color::WHITE,
                    width: border_width,
                    radius: 0.0.into(),
                },
                ..Default::default()
            })
            .boxed()
        } else if self.marked {
            center(svg(flag).width(20).height(20)).boxed()
        // } else if self.state == crate::game::CellState::Mine {
        //     center(
        //         svg(bomb)
        //             .style(|_, _| svg::Style {
        //                 color: Some(Color::from_rgb(0.8, 0.5, 0.5)),
        //             })
        //             .width(20)
        //             .height(20),
        //     )
        //     .boxed()
        } else {
            space().boxed()
        }
    }

    fn cell_color(&self) -> Color {
        if self.revealed {
            color!(0x888888)
        } else {
            color!(0xaaaaaa)
        }
    }

    fn text_color(n: u32) -> Color {
        match n {
            1 => color!(0x0000ff),
            2 => color!(0x008000),
            3 => color!(0xff0000),
            4 => color!(0x000080),
            5 => color!(0x800000),
            6 => color!(0x008080),
            7 => color!(0x000000),
            8 => color!(0xa0a0a0),
            _ => color!(0xffffff),
        }
    }
}
