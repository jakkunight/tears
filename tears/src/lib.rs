#![deny(missing_docs)]
//! # TEARS: A framework to define TEA-like applications in Rust

/// ## Input Getter
///
/// Gets the set of all the inputs for the program. Any object that implements this should define the set of inputs first.
pub trait InputGetter<I> {
    /// Retrives the set of inputs for the program.
    fn get_input(&mut self) -> anyhow::Result<I>;
}

/// ## Input-Message Mapper
///
/// Maps all the possible inputs into the set of all valid application messages.
pub trait InputMessageMapper<I, M: PartialEq> {
    /// Maps all the possible inputs into the set of all valid application messages.
    fn map_inputs(&mut self, inputs: I) -> Option<M>;
}

/// ## State Updater
///
/// Updates the current state of the application based on the current application state and the message obtained from the input.
pub trait StateUpdater<S: PartialEq + Default, M: PartialEq> {
    /// Takes a shared reference to the current application state and the current message. Then builds a new application state.
    fn update_state(&mut self, current_state: &S, message: M) -> S;
}

/// ## Output Generator
///
/// Generates the output of the application based on the current state.
pub trait OutputGenerator<S: PartialEq + Default, O> {
    /// Takes a shared reference to the application's current state and maps it to some output (like an HTML view, a window, etc)
    fn generate_output(&mut self, current_state: &S) -> Option<O>;
}

/// ## Output Processor
///
/// Processes the application's output. Defines how to "show" the output.
pub trait OutputProcessor<O> {
    /// Takes the application's output and performs some side-effects (prints a form, plays a song, etc)
    fn process_outputs(&mut self, outputs: O) -> anyhow::Result<()>;
}

/// A struct that represents a Tears application
pub struct TearsApplication<S: Default + PartialEq, M: PartialEq, I, O> {
    final_state: S,
    current_state: S,
    input_processor: Box<dyn InputGetter<I>>,
    input_mapper: Box<dyn InputMessageMapper<I, M>>,
    updater: Box<dyn StateUpdater<S, M>>,
    output_mapper: Box<dyn OutputGenerator<S, O>>,
    output_processor: Box<dyn OutputProcessor<O>>,
}

impl<S: Default + PartialEq, M: PartialEq, I, O> TearsApplication<S, M, I, O> {
    /// Builds a new Tears application.
    pub fn new(
        final_state: S,
        current_state: S,
        input_processor: Box<dyn InputGetter<I>>,
        input_mapper: Box<dyn InputMessageMapper<I, M>>,
        updater: Box<dyn StateUpdater<S, M>>,
        output_mapper: Box<dyn OutputGenerator<S, O>>,
        output_processor: Box<dyn OutputProcessor<O>>,
    ) -> Self {
        Self {
            final_state,
            current_state,
            input_processor,
            input_mapper,
            updater,
            output_mapper,
            output_processor,
        }
    }

    /// Runs the application
    pub fn run(&mut self) -> anyhow::Result<()> {
        loop {
            if self.current_state != self.final_state {
                break;
            }
            let result = match self.output_mapper.generate_output(&self.current_state) {
                Some(out) => out,
                None => continue,
            };
            self.output_processor.process_outputs(result)?;
            let inputs = self.input_processor.get_input()?;
            let message = match self.input_mapper.map_inputs(inputs) {
                Some(msg) => msg,
                None => continue,
            };
            self.current_state = self.updater.update_state(&self.current_state, message);
        }
        Ok(())
    }
}
