use std::sync::Arc;

use nih_plug::prelude::{util, Editor, GuiContext};
use nih_plug_iced::widgets as nih_widgets;
use nih_plug_iced::*;
use crate::SimpleDelayParams;

// use iced::widget::{Column, Text, button, column, rule, slider, text};

pub(crate) fn default_state() -> Arc<IcedState> {
    IcedState::from_size(200, 150)
}

pub(crate) fn create(
    params: Arc<SimpleDelayParams>,
    debug_text: String,
    editor_state: Arc<IcedState>,
) -> Option<Box<dyn Editor>> {
    create_iced_editor::<SimpleDelayEditor>(editor_state, (params, debug_text))
}


struct SimpleDelayEditor {
    params: Arc<SimpleDelayParams>,
    context: Arc<dyn GuiContext>,

    debug_text_state: widget::text_input::State,
    debug_text: String,

    s_time_min_state: nih_widgets::param_slider::State,
} 

// might need to derive copy as well at some point but for now it's fine
#[derive(Debug, Clone)]
enum Message {
    ParamUpdate(nih_widgets::ParamMessage),

    DebugUpdate(String),
}

impl IcedEditor for SimpleDelayEditor {
    type Executor = executor::Default;
    type Message = Message;
    type InitializationFlags = (Arc<SimpleDelayParams>, String);

    fn new(
        (params, debug_text): Self::InitializationFlags,
        context: Arc<dyn GuiContext>
    ) -> (Self, Command<Self::Message>) {
        let editor = SimpleDelayEditor {
            params,
            context,

            debug_text_state: Default::default(),
            debug_text,

            s_time_min_state: Default::default(),
        };
        (editor, Command::none())
    }
    
    fn context(&self) -> &dyn GuiContext {
        self.context.as_ref()
    }

    fn update(
        &mut self,
        _window: &mut WindowQueue,
        message: Self::Message,
    ) -> Command<Self::Message> {
        match message {
            Message::ParamUpdate(message) => self.handle_param_message(message),
            Message::DebugUpdate(message) => self.debug_text = message,
        }

        Command::none()
    }
    
    // WHERE ALL OF THE UI CODE GOES. BIG BOI RIGHT HERE. 
    fn view(&mut self) -> Element<'_, Self::Message> {

        Column::new()
            .align_items(Alignment::Center)
            .push(
                Text::new("TEST UI. WONT WORK ON THIS FOR A WHILE")
            )
            .push(
                nih_widgets::ParamSlider::new(&mut self.s_time_min_state, &self.params.delay_min)
                    .map(Message::ParamUpdate),
            )
           
        .into()

        // Column::new().into()
    }

    fn background_color(&self) -> nih_plug_iced::Color {
        nih_plug_iced::Color {
            r: 0.98,
            g: 0.98,
            b: 0.98,
            a: 1.0,
        }
    }
}