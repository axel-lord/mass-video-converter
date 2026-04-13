//! Mass video conversion tool.

pub mod cli {
    //! Implementation of [Cli] of application.

    /// Convert multiple video files along with
    /// directory structure.
    #[derive(Debug, ::clap::Parser)]
    pub struct Cli {
        /// Message to write to screen.
        #[arg(default_value = "Hello!")]
        pub message: String,
    }
}

pub mod app {
    //! Implementation of [App].

    use ::ratatui::{DefaultTerminal, Frame};
    use ::smol::stream::StreamExt;

    use crate::cli::Cli;

    /// Application state.
    #[derive(Debug)]
    pub struct App {
        /// Message to draw.
        message: String,
    }

    impl App {
        /// Create a new application from cli.
        pub fn new(cli: Cli) -> Self {
            let Cli { message } = cli;
            App { message }
        }

        /// Render frame.
        fn render(&self, frame: &mut Frame) {
            frame.render_widget(self.message.as_str(), frame.area());
        }

        /// Run application.
        ///
        /// Must be in a ratatui context.
        ///
        /// # Errors
        /// On severe application errors.
        pub async fn run(self, terminal: &mut DefaultTerminal) -> ::color_eyre::Result<()> {
            let mut events = ::crossterm::event::EventStream::new();
            loop {
                terminal.draw(|frame| self.render(frame))?;
                let Some(event) = events.next().await else {
                    break;
                };

                let event = event?;
                if event.is_key_press() {
                    break;
                }
            }
            Ok(())
        }
    }
}
