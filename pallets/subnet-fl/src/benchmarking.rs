#![cfg(feature = "runtime-benchmarks")]

use super::*;
use crate::Pallet as SubnetFl;
use frame_benchmarking::v2::*;
use frame_system::RawOrigin;

#[benchmarks]
mod benches {
	use super::*;

	#[benchmark]
	fn create_subnet() {
		let caller: T::AccountId = whitelisted_caller();
		let metadata = vec![0u8; 8];
		let spec = vec![0u8; 8];
		let stake = T::MinSubnetStake::get();
		#[block]
		{
			SubnetFl::<T>::create_subnet(
				RawOrigin::Signed(caller).into(),
				metadata,
				spec,
				1,
				1,
				stake,
			)?;
		}
	}

	impl_benchmark_test_suite!(
		SubnetFl,
		crate::mock::new_test_ext(),
		crate::mock::Test
	);
}

