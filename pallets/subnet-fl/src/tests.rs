use crate::mock::*;
use frame_support::{assert_ok, traits::Currency};

#[test]
fn create_subnet_works() {
	new_test_ext().execute_with(|| {
		let who = 1u64;
		let stake = 1_000u64;
		let metadata = b"testnet".to_vec();
		let spec = b"model".to_vec();

		// fund account
		<pallet_balances::Pallet<Test> as Currency<_>>::make_free_balance_be(&who, 10_000);

		assert_ok!(SubnetFl::create_subnet(
			RuntimeOrigin::signed(who),
			metadata,
			spec,
			1,
			1,
			stake
		));
	});
}

