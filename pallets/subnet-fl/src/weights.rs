use frame_support::weights::Weight;

pub trait WeightInfo {
	fn create_subnet() -> Weight;
	fn register_trainer() -> Weight;
	fn register_validator() -> Weight;
	fn register_aggregator() -> Weight;
	fn stake_more() -> Weight;
	fn unstake() -> Weight;
	fn withdraw_unstaked() -> Weight;
	fn start_round() -> Weight;
	fn submit_model_update() -> Weight;
	fn submit_validation() -> Weight;
	fn finalize_round() -> Weight;
}

impl WeightInfo for () {
	fn create_subnet() -> Weight {
		Weight::from_parts(10_000, 0)
	}
	fn register_trainer() -> Weight {
		Weight::from_parts(10_000, 0)
	}
	fn register_validator() -> Weight {
		Weight::from_parts(10_000, 0)
	}
	fn register_aggregator() -> Weight {
		Weight::from_parts(10_000, 0)
	}
	fn stake_more() -> Weight {
		Weight::from_parts(10_000, 0)
	}
	fn unstake() -> Weight {
		Weight::from_parts(10_000, 0)
	}
	fn withdraw_unstaked() -> Weight {
		Weight::from_parts(10_000, 0)
	}
	fn start_round() -> Weight {
		Weight::from_parts(10_000, 0)
	}
	fn submit_model_update() -> Weight {
		Weight::from_parts(10_000, 0)
	}
	fn submit_validation() -> Weight {
		Weight::from_parts(10_000, 0)
	}
	fn finalize_round() -> Weight {
		Weight::from_parts(10_000, 0)
	}
}

