mod filter;
pub use filter::Filter;

mod filters;
pub use filters::bias::Bias;
pub use filters::biquad::Biquad;
pub use filters::gain::Gain;
pub use filters::high_pass::HighPass;
pub use filters::low_pass::LowPass;
pub use filters::moving_avg::Exponential as ExpMovingAverage;
pub use filters::moving_avg::Simple as MovingAverage;
pub use filters::saturator::Saturator;
