use crate::cell::{Direction, Point};
use crate::worm::Worm;
use rand::rngs::ThreadRng;
use rand::thread_rng;
use ratatui::{
    layout::Rect,
    prelude::Color,
    symbols::Marker,
    widgets::{
        canvas::{Canvas, Rectangle},
        {Block, Widget},
    },
};
use std::default::Default;

#[derive(Debug)]
pub struct Playground {
    rng: ThreadRng,
    worm: Worm,
    food: Point,
    scale_x: f64,
}

impl Playground {
    pub fn tick(&mut self) {
        if self.worm.eat(&self.food) {
            self.food = Point::at_random(&mut self.rng)
        }

        if self.alive() {
            self.worm.step();
        } else {
            panic!("You lose!")
        }
    }

    pub fn alive(&self) -> bool {
        !self.worm.is_crashed()
    }

    pub fn move_left(&mut self) {
        self.worm.turn(&Direction::Left);
    }

    pub fn move_right(&mut self) {
        self.worm.turn(&Direction::Right);
    }

    pub fn move_down(&mut self) {
        self.worm.turn(&Direction::Down);
    }

    pub fn move_up(&mut self) {
        self.worm.turn(&Direction::Up);
    }

    fn get_x(&self, p: &Point) -> f64 {
        p.x as f64 * self.scale_x
    }

    fn get_y(&self, p: &Point) -> f64 {
        p.y as f64 * self.scale_x
    }

    pub fn canvas(&mut self, area: Rect) -> impl Widget + '_ {
        let head = self.worm.head();
        let title = format!(
            "Worm: size: {} [h: {:03}, {:03}]. Next Food: [{:03}, {:03}]",
            self.worm.size(),
            head.x,
            head.y,
            self.food.x,
            self.food.y
        );
        self.scale_x = self.food.fit(area);
        self.worm.points_mut().iter_mut().for_each(|p| {
            p.fit(area);
        });

        Canvas::default()
            .block(Block::bordered().title(title))
            .marker(Marker::Block)
            .x_bounds([0.0, area.width as f64])
            .y_bounds([0.0, area.height as f64])
            .paint(move |ctx| {
                ctx.draw(&self.rectangle(&self.food, Default::default()));
                self.worm
                    .points()
                    .iter()
                    .for_each(|&p| ctx.draw(&self.rectangle(p, Color::Red)));
            })
    }

    fn rectangle(&self, p: &Point, color: Color) -> Rectangle {
        Rectangle {
            x: self.get_x(p),
            y: self.get_y(p),
            width: 0.0,
            height: 0.0,
            color,
        }
    }
}

impl Default for Playground {
    fn default() -> Self {
        let mut rng = thread_rng();
        let worm = Worm::new(&mut rng);
        let food = Point::at_random(&mut rng);
        Self {
            rng,
            worm,
            food,
            scale_x: 1.0,
        }
    }
}
