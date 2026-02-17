use crate as pallet_subnet_fl;
use frame_support::parameter_types;
use frame_system as system;
use sp_core::H256;
use sp_runtime::{
	traits::{BlakeTwo256, IdentityLookup},
	BuildStorage,
};

type UncheckedExtrinsic = frame_system::mocking::MockUncheckedExtrinsic<Test>;
type Block = frame_system::mocking::MockBlock<Test>;

frame_support::construct_runtime!(
	pub enum Test
	where
		Block = Block,
		NodeBlock = Block,
		UncheckedExtrinsic = UncheckedExtrinsic,
	{
		System: frame_system,
		Balances: pallet_balances,
		SubnetFl: pallet_subnet_fl,
	}
);

parameter_types! {
	pub const BlockHashCount: u64 = 250;
	pub const ExistentialDeposit: u64 = 1;
	pub const MaxTaskMetaLen: u32 = 256;
	pub const MaxModelSpecLen: u32 = 64;
	pub const UnstakeLockBlocks: u64 = 10;
	pub const ValidationQuorumPercent: u8 = 50;
	pub const MinSubnetStake: u64 = 1_000;
	pub const MinTrainerStake: u64 = 100;
	pub const MinValidatorStake: u64 = 100;
	pub const MinAggregatorStake: u64 = 100;
	pub const RewardPerRound: u64 = 10;
	pub const SubnetFlPalletId: frame_support::PalletId = frame_support::PalletId(*b"subnetfl");
}

impl system::Config for Test {
	type BaseCallFilter = frame_support::traits::Everything;
	type BlockWeights = ();
	type BlockLength = ();
	type DbWeight = ();
	type Origin = RuntimeOrigin;
	type Nonce = u64;
	type Block = Block;
	type Hash = H256;
	type Hashing = BlakeTwo256;
	type AccountId = u64;
	type Lookup = IdentityLookup<Self::AccountId>;
	type BlockHashCount = BlockHashCount;
	type Version = ();
	type PalletInfo = PalletInfo;
	type AccountData = pallet_balances::AccountData<u64>;
	type OnNewAccount = ();
	type OnKilledAccount = ();
	type SystemWeightInfo = ();
	type SS58Prefix = ();
	type OnSetCode = ();
	type MaxConsumers = frame_support::traits::ConstU32<16>;
	type RuntimeTask = ();
}

impl pallet_balances::Config for Test {
	type Balance = u64;
	type DustRemoval = ();
	type RuntimeEvent = RuntimeEvent;
	type ExistentialDeposit = ExistentialDeposit;
	type AccountStore = System;
	type MaxLocks = ();
	type MaxReserves = ();
	type ReserveIdentifier = [u8; 8];
	type WeightInfo = ();
	type FreezeIdentifier = ();
	type MaxFreezes = ();
	type MaxHolds = ();
	type MaxReservesOnHold = ();
	type RuntimeHoldReason = ();
	type RuntimeFreezeReason = ();
	type DoneSlashHandler = ();
}

impl pallet_subnet_fl::Config for Test {
	type RuntimeEvent = RuntimeEvent;
	type Currency = pallet_balances::Pallet<Test>;
	type PalletId = SubnetFlPalletId;
	type MinSubnetStake = MinSubnetStake;
	type MinTrainerStake = MinTrainerStake;
	type MinValidatorStake = MinValidatorStake;
	type MinAggregatorStake = MinAggregatorStake;
	type RewardPerRound = RewardPerRound;
	type MaxTaskMetaLen = MaxTaskMetaLen;
	type MaxModelSpecLen = MaxModelSpecLen;
	type UnstakeLockBlocks = UnstakeLockBlocks;
	type ValidationQuorumPercent = ValidationQuorumPercent;
	type WeightInfo = ();
}

pub fn new_test_ext() -> sp_io::TestExternalities {
	let t = system::GenesisConfig::<Test>::default()
		.build_storage()
		.unwrap();
	let mut ext = sp_io::TestExternalities::new(t);
	ext.execute_with(|| System::set_block_number(1));
	ext
}

