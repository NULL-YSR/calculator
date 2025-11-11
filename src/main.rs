use druid::widget::{Button, Flex, Label};
use druid::{AppLauncher, Data, Lens, Widget, WidgetExt, WindowDesc};
use std::fmt;

#[derive(Clone, Data, Lens)]
struct Calculator {
    display: String,           // Kawalski Status Report
    first_number: Option<f64>, // Aw, Look it our first number
    operator: Option<char>,    // you have always had a posative impact in my life
    waiting_for_second_number: bool, // Come on Pick a number
}

impl fmt::Display for Calculator {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}", self.display)
    }
}



fn main() {
    let main_window = WindowDesc::new(build_calculator_ui())
        .title("Simple Calculator")
        .window_size((250.0, 300.0));

    let initial_calc = Calculator {
        display: "0".to_string(),
        first_number: None,
        operator: None,
        waiting_for_second_number: false,
    };

    AppLauncher::with_window(main_window)
        .launch(initial_calc)
        .expect("Failed to start calculator");
}


fn handle_number_input(data: &mut Calculator, num: i32) {
    if data.waiting_for_second_number {
        data.display = num.to_string();
        data.waiting_for_second_number = false;
    } else if data.display == "0" {
        data.display = num.to_string();
    } else {
        data.display.push_str(&num.to_string());
    }
}

fn handle_operation(data: &mut Calculator, op: char) {
    if let Ok(current_value) = data.display.parse::<f64>() {
        data.first_number = Some(current_value);
        data.operator = Some(op);
        data.waiting_for_second_number = true;
    }
}

fn handle_equals(data: &mut Calculator) {
    if let (Some(first), Some(op)) = (data.first_number, data.operator) {
        if let Ok(second) = data.display.parse::<f64>() {
            let result = match op {
                '+' => first + second,
                '-' => first - second,
                '×' => first * second,
                '÷' => first/second,
                _ => 0.0,
            };
            
            data.display = result.to_string();
            data.first_number = None;
            data.operator = None;
            data.waiting_for_second_number = true;
        }
    }
}

fn handle_clear(data: &mut Calculator) {
    data.display = "0".to_string();
    data.first_number = None;
    data.operator = None;
    data.waiting_for_second_number = false;
}

fn build_calculator_ui() -> impl Widget<Calculator> {
    let display = Label::new(|data: &Calculator, _env: &_| data.display.clone())
        .with_text_size(24.0)
        .padding(10.0)
        .background(druid::Color::GRAY)
        .expand_width()
        .fix_height(60.0);

    fn number_button(num: i32) -> impl Widget<Calculator> {
        Button::new(num.to_string()).on_click(move |_event, data: &mut Calculator, _env| {
            handle_number_input(data, num);
        })
    }

    fn op_button(label: &'static str, op: char) -> impl Widget<Calculator> {
        Button::new(label).on_click(move |_event, data: &mut Calculator, _env| {
            handle_operation(data, op);
        })
    }

    let equals_btn = Button::new("=").on_click(|_event, data: &mut Calculator, _env| {
        handle_equals(data);
    });

    let clear_btn = Button::new("C").on_click(|_event, data: &mut Calculator, _env| {
        handle_clear(data);
    });

    let buttons = Flex::column()
        .with_child(
            Flex::row()
                .with_child(number_button(7))
                .with_child(number_button(8))
                .with_child(number_button(9))
                .with_child(op_button("+", '+')),
        )
        .with_child(
            Flex::row()
                .with_child(number_button(4))
                .with_child(number_button(5))
                .with_child(number_button(6))
                .with_child(op_button("-", '-')),
        )
        .with_child(
            Flex::row()
                .with_child(number_button(1))
                .with_child(number_button(2))
                .with_child(number_button(3))
                .with_child(op_button("×", '×')),
        )
        .with_child(
            Flex::row()
                .with_child(clear_btn)
                .with_child(number_button(0))
                .with_child(equals_btn)
                .with_child(op_button("÷", '÷')),
        );

    Flex::column()
        .with_child(display)
        .with_child(buttons)
}

