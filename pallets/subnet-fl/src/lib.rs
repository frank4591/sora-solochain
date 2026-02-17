#![cfg_attr(not(feature = "std"), no_std)]

extern crate alloc;

pub use pallet::*;

#[cfg(test)]
mod mock;

#[cfg(test)]
mod tests;

#[cfg(feature = "runtime-benchmarks")]
mod benchmarking;

pub mod weights;
pub use weights::*;

#[frame_support::pallet]
pub mod pallet {
	use super::*;
	use frame_support::{
		pallet_prelude::*,
		traits::{Currency, ReservableCurrency, ExistenceRequirement},
		BoundedVec,
		PalletId,
	};
	use alloc::vec::Vec;
	use frame_system::pallet_prelude::*;
	use sp_runtime::traits::{AccountIdConversion, Saturating, Zero, SaturatedConversion};

	pub type SubnetId = u32;
	pub type RoundNumber = u32;

	type AccountIdOf<T> = <T as frame_system::Config>::AccountId;
	type BlockNumberFor<T> = frame_system::pallet_prelude::BlockNumberFor<T>;
	type HashOf<T> = <T as frame_system::Config>::Hash;
	type BalanceOf<T> =
		<<T as Config>::Currency as Currency<<T as frame_system::Config>::AccountId>>::Balance;

	#[pallet::config]
	pub trait Config: frame_system::Config {
		type RuntimeEvent: From<Event<Self>> + IsType<<Self as frame_system::Config>::RuntimeEvent>;

		type Currency: ReservableCurrency<Self::AccountId>;

		#[pallet::constant]
		type PalletId: Get<PalletId>;

		#[pallet::constant]
		type MinSubnetStake: Get<BalanceOf<Self>>;

		#[pallet::constant]
		type MinTrainerStake: Get<BalanceOf<Self>>;

		#[pallet::constant]
		type MinValidatorStake: Get<BalanceOf<Self>>;

		#[pallet::constant]
		type MinAggregatorStake: Get<BalanceOf<Self>>;

		#[pallet::constant]
		type RewardPerRound: Get<BalanceOf<Self>>;

		#[pallet::constant]
		type MaxTaskMetaLen: Get<u32>;

		#[pallet::constant]
		type MaxModelSpecLen: Get<u32>;

		#[pallet::constant]
		type UnstakeLockBlocks: Get<BlockNumberFor<Self>>;

		#[pallet::constant]
		type ValidationQuorumPercent: Get<u8>;

		type WeightInfo: WeightInfo;
	}

	#[derive(Clone, Encode, Decode, PartialEq, RuntimeDebug, TypeInfo, MaxEncodedLen)]
	pub enum SubnetStatus {
		Pending,
		Active,
		Paused,
		Terminated,
	}

	#[derive(Clone, Encode, Decode, PartialEq, RuntimeDebug, TypeInfo, MaxEncodedLen)]
	pub enum RoundStatus {
		Idle,
		CollectingUpdates,
		ValidatingUpdates,
		Finalizing,
		Completed,
	}

	#[derive(Clone, Encode, Decode, PartialEq, RuntimeDebug, TypeInfo, MaxEncodedLen)]
	pub enum Role {
		Trainer,
		Validator,
		Aggregator,
	}

	#[derive(Clone, Encode, Decode, PartialEq, RuntimeDebug, TypeInfo, MaxEncodedLen)]
	#[scale_info(skip_type_params(T))]
	pub struct Subnet<T: Config> {
		pub owner: AccountIdOf<T>,
		pub aggregator: Option<AccountIdOf<T>>,
		pub status: SubnetStatus,
		pub task_metadata: BoundedVec<u8, T::MaxTaskMetaLen>,
		pub model_specialization: BoundedVec<u8, T::MaxModelSpecLen>,
		pub global_model_hash: Option<HashOf<T>>,
		pub round: RoundNumber,
		pub min_trainers: u32,
		pub min_validators: u32,
		pub reward_pool: BalanceOf<T>,
		pub created_at: BlockNumberFor<T>,
		pub last_updated: BlockNumberFor<T>,
	}

	#[derive(Clone, Encode, Decode, PartialEq, RuntimeDebug, TypeInfo, MaxEncodedLen)]
	#[scale_info(skip_type_params(T))]
	pub struct ParticipantInfo<T: Config> {
		pub role: Role,
		pub stake: BalanceOf<T>,
		pub reputation: u32,
		pub model_specialization: BoundedVec<u8, T::MaxModelSpecLen>,
		pub joined_at: BlockNumberFor<T>,
		pub active: bool,
		pub total_rounds: u32,
		pub missed_rounds: u32,
		pub malicious_flags: u32,
	}

	#[derive(Clone, Encode, Decode, PartialEq, RuntimeDebug, TypeInfo, MaxEncodedLen)]
	#[scale_info(skip_type_params(T))]
	pub struct SubnetMembers<T: Config> {
		pub trainers: BoundedVec<AccountIdOf<T>, ConstU32<1024>>,
		pub validators: BoundedVec<AccountIdOf<T>, ConstU32<256>>,
		pub aggregators: BoundedVec<AccountIdOf<T>, ConstU32<32>>,
	}

	#[derive(Clone, Encode, Decode, PartialEq, RuntimeDebug, TypeInfo, MaxEncodedLen)]
	#[scale_info(skip_type_params(T))]
	pub struct RoundState<T: Config> {
		pub status: RoundStatus,
		pub start_block: BlockNumberFor<T>,
		pub update_deadline: BlockNumberFor<T>,
		pub validation_deadline: BlockNumberFor<T>,
		pub aggregated_model_hash: Option<HashOf<T>>,
		pub total_updates: u32,
		pub total_validations: u32,
	}

	#[derive(Clone, Encode, Decode, PartialEq, RuntimeDebug, TypeInfo, MaxEncodedLen)]
	#[scale_info(skip_type_params(T))]
	pub struct ModelCommit<T: Config> {
		pub update_hash: HashOf<T>,
		pub commitment: HashOf<T>,
		pub submitted_at: BlockNumberFor<T>,
		pub num_samples: u32,
		pub local_loss: u64,
		pub local_accuracy: u64,
	}

	#[derive(Clone, Encode, Decode, PartialEq, RuntimeDebug, TypeInfo, MaxEncodedLen)]
	#[scale_info(skip_type_params(T))]
	pub struct Validation<T: Config> {
		pub is_valid: bool,
		pub score: u32,
		pub evidence_hash: Option<HashOf<T>>,
		pub submitted_at: BlockNumberFor<T>,
	}

	#[derive(Clone, Encode, Decode, PartialEq, RuntimeDebug, TypeInfo, MaxEncodedLen)]
	#[scale_info(skip_type_params(T))]
	pub struct PendingUnstake<T: Config> {
		pub amount: BalanceOf<T>,
		pub unlock_block: BlockNumberFor<T>,
	}

	#[pallet::pallet]
	pub struct Pallet<T>(_);	

	// Manual Default implementation so that `SubnetMembers<T>` can be used
	// as a `ValueQuery` in storage without requiring `T: Default`.
	impl<T: Config> Default for SubnetMembers<T> {
		fn default() -> Self {
			Self {
				trainers: BoundedVec::default(),
				validators: BoundedVec::default(),
				aggregators: BoundedVec::default(),
			}
		}
	}

	#[pallet::storage]
	#[pallet::getter(fn subnet_counter)]
	pub type SubnetCounter<T: Config> = StorageValue<_, SubnetId, ValueQuery>;

	#[pallet::storage]
	#[pallet::getter(fn subnets)]
	pub type Subnets<T: Config> =
		StorageMap<_, Blake2_128Concat, SubnetId, Subnet<T>>;

	#[pallet::storage]
	#[pallet::getter(fn participants)]
	pub type Participants<T: Config> = StorageDoubleMap<
		_,
		Blake2_128Concat,
		SubnetId,
		Blake2_128Concat,
		AccountIdOf<T>,
		ParticipantInfo<T>,
	>;

	#[pallet::storage]
	#[pallet::getter(fn stakes)]
	pub type Stakes<T: Config> = StorageDoubleMap<
		_,
		Blake2_128Concat,
		SubnetId,
		Blake2_128Concat,
		AccountIdOf<T>,
		BalanceOf<T>,
		ValueQuery,
	>;

	#[pallet::storage]
	#[pallet::getter(fn members)]
	pub type SubnetMembersStorage<T: Config> =
		StorageMap<_, Blake2_128Concat, SubnetId, SubnetMembers<T>, ValueQuery>;

	#[pallet::storage]
	#[pallet::getter(fn round_info)]
	pub type RoundInfo<T: Config> = StorageDoubleMap<
		_,
		Blake2_128Concat,
		SubnetId,
		Blake2_128Concat,
		RoundNumber,
		RoundState<T>,
	>;

	#[pallet::storage]
	#[pallet::getter(fn current_round)]
	pub type CurrentRound<T: Config> =
		StorageMap<_, Blake2_128Concat, SubnetId, RoundNumber, ValueQuery>;

	#[pallet::storage]
	#[pallet::getter(fn model_commits)]
	pub type ModelCommits<T: Config> = StorageNMap<
		_,
		(
			NMapKey<Blake2_128Concat, SubnetId>,
			NMapKey<Blake2_128Concat, RoundNumber>,
			NMapKey<Blake2_128Concat, AccountIdOf<T>>,
		),
		ModelCommit<T>,
	>;

	#[pallet::storage]
	#[pallet::getter(fn validation_commits)]
	pub type ValidationCommits<T: Config> = StorageNMap<
		_,
		(
			NMapKey<Blake2_128Concat, SubnetId>,
			NMapKey<Blake2_128Concat, RoundNumber>,
			NMapKey<Blake2_128Concat, AccountIdOf<T>>, // validator
			NMapKey<Blake2_128Concat, AccountIdOf<T>>, // trainer
		),
		Validation<T>,
	>;

	#[pallet::storage]
	#[pallet::getter(fn pending_unstakes)]
	pub type PendingUnstakes<T: Config> = StorageDoubleMap<
		_,
		Blake2_128Concat,
		SubnetId,
		Blake2_128Concat,
		AccountIdOf<T>,
		PendingUnstake<T>,
	>;

	#[pallet::storage]
	#[pallet::getter(fn subnet_reputation)]
	pub type SubnetReputation<T: Config> = StorageDoubleMap<
		_,
		Blake2_128Concat,
		SubnetId,
		Blake2_128Concat,
		AccountIdOf<T>,
		u32,
		ValueQuery,
	>;

	#[pallet::event]
	#[pallet::generate_deposit(pub(super) fn deposit_event)]
	pub enum Event<T: Config> {
		SubnetCreated {
			subnet_id: SubnetId,
			owner: AccountIdOf<T>,
			stake: BalanceOf<T>,
		},
		TrainerRegistered {
			subnet_id: SubnetId,
			trainer: AccountIdOf<T>,
			stake: BalanceOf<T>,
		},
		ValidatorRegistered {
			subnet_id: SubnetId,
			validator: AccountIdOf<T>,
			stake: BalanceOf<T>,
		},
		AggregatorRegistered {
			subnet_id: SubnetId,
			aggregator: AccountIdOf<T>,
			stake: BalanceOf<T>,
		},
		StakeIncreased {
			subnet_id: SubnetId,
			who: AccountIdOf<T>,
			new_stake: BalanceOf<T>,
		},
		StakeUnstaked {
			subnet_id: SubnetId,
			who: AccountIdOf<T>,
			amount: BalanceOf<T>,
			unlock_block: BlockNumberFor<T>,
		},
		StakeWithdrawn {
			subnet_id: SubnetId,
			who: AccountIdOf<T>,
			amount: BalanceOf<T>,
		},
		SubnetActivated {
			subnet_id: SubnetId,
		},
		SubnetPaused {
			subnet_id: SubnetId,
		},
		SubnetTerminated {
			subnet_id: SubnetId,
		},
		RoundStarted {
			subnet_id: SubnetId,
			round: RoundNumber,
			global_model_hash: HashOf<T>,
		},
		ModelUpdateSubmitted {
			subnet_id: SubnetId,
			round: RoundNumber,
			trainer: AccountIdOf<T>,
		},
		ValidationSubmitted {
			subnet_id: SubnetId,
			round: RoundNumber,
			validator: AccountIdOf<T>,
			trainer: AccountIdOf<T>,
		},
		RoundFinalized {
			subnet_id: SubnetId,
			round: RoundNumber,
			aggregated_model_hash: HashOf<T>,
			total_reward: BalanceOf<T>,
		},
		ParticipantSlashed {
			subnet_id: SubnetId,
			who: AccountIdOf<T>,
			amount: BalanceOf<T>,
			reason: u8,
		},
		ReputationUpdated {
			subnet_id: SubnetId,
			who: AccountIdOf<T>,
			new_reputation: u32,
		},
	}

	#[pallet::error]
	pub enum Error<T> {
		SubnetNotFound,
		SubnetTerminated,
		SubnetNotActive,
		NotOwner,
		NotAggregator,
		AlreadyRegistered,
		NotRegistered,
		InsufficientStake,
		RoleMismatch,
		StillActiveInRound,
		NoPendingUnstake,
		UnstakeLocked,
		RoundNotFound,
		RoundNotCollecting,
		RoundNotValidating,
		RoundAlreadyActive,
		UpdateDeadlinePassed,
		ValidationDeadlinePassed,
		AlreadySubmittedUpdate,
		QuorumNotReached,
		NoRewardPool,
		ZeroWeight,
		InvalidHash,
		Overflow,
		MetadataTooLong,
		ModelSpecTooLong,
	}

	#[pallet::hooks]
	impl<T: Config> Hooks<BlockNumberFor<T>> for Pallet<T> {}

	#[pallet::call]
	impl<T: Config> Pallet<T> {
		#[pallet::call_index(0)]
		#[pallet::weight(T::WeightInfo::create_subnet())]
		pub fn create_subnet(
			origin: OriginFor<T>,
			task_metadata: Vec<u8>,
			model_specialization: Vec<u8>,
			min_trainers: u32,
			min_validators: u32,
			initial_stake: BalanceOf<T>,
		) -> DispatchResult {
			let who = ensure_signed(origin)?;

			ensure!(
				initial_stake >= T::MinSubnetStake::get(),
				Error::<T>::InsufficientStake
			);

			let meta: BoundedVec<u8, T::MaxTaskMetaLen> =
				BoundedVec::try_from(task_metadata).map_err(|_| Error::<T>::MetadataTooLong)?;
			let spec: BoundedVec<u8, T::MaxModelSpecLen> =
				BoundedVec::try_from(model_specialization)
					.map_err(|_| Error::<T>::ModelSpecTooLong)?;

			T::Currency::reserve(&who, initial_stake)?;

			let subnet_id = SubnetCounter::<T>::get();
			let now = <frame_system::Pallet<T>>::block_number();

			let subnet = Subnet::<T> {
				owner: who.clone(),
				aggregator: None,
				status: SubnetStatus::Pending,
				task_metadata: meta,
				model_specialization: spec,
				global_model_hash: None,
				round: 0,
				min_trainers,
				min_validators,
				reward_pool: initial_stake,
				created_at: now,
				last_updated: now,
			};

			Subnets::<T>::insert(subnet_id, subnet);
			SubnetCounter::<T>::put(subnet_id + 1);

			Self::deposit_event(Event::SubnetCreated {
				subnet_id,
				owner: who,
				stake: initial_stake,
			});

			Ok(())
		}

		#[pallet::call_index(1)]
		#[pallet::weight(T::WeightInfo::register_trainer())]
		pub fn register_trainer(
			origin: OriginFor<T>,
			subnet_id: SubnetId,
			model_specialization: Vec<u8>,
			stake_amount: BalanceOf<T>,
		) -> DispatchResult {
			let who = ensure_signed(origin)?;
			let mut subnet = Self::ensure_active_or_pending_subnet(subnet_id)?;

			ensure!(
				!Participants::<T>::contains_key(subnet_id, &who),
				Error::<T>::AlreadyRegistered
			);
			ensure!(
				stake_amount >= T::MinTrainerStake::get(),
				Error::<T>::InsufficientStake
			);

			let spec: BoundedVec<u8, T::MaxModelSpecLen> =
				BoundedVec::try_from(model_specialization)
					.map_err(|_| Error::<T>::ModelSpecTooLong)?;

			T::Currency::reserve(&who, stake_amount)?;

			let now = <frame_system::Pallet<T>>::block_number();
			let info = ParticipantInfo::<T> {
				role: Role::Trainer,
				stake: stake_amount,
				reputation: 0,
				model_specialization: spec,
				joined_at: now,
				active: true,
				total_rounds: 0,
				missed_rounds: 0,
				malicious_flags: 0,
			};
			Participants::<T>::insert(subnet_id, &who, info);
			Stakes::<T>::insert(subnet_id, &who, stake_amount);
			SubnetReputation::<T>::insert(subnet_id, &who, 0);

			SubnetMembersStorage::<T>::mutate(subnet_id, |m| {
				let _ = m.trainers.try_push(who.clone());
			});

			subnet.last_updated = now;
			Subnets::<T>::insert(subnet_id, subnet);

			Self::deposit_event(Event::TrainerRegistered {
				subnet_id,
				trainer: who.clone(),
				stake: stake_amount,
			});

			Self::maybe_activate_subnet(subnet_id)?;

			Ok(())
		}

		#[pallet::call_index(2)]
		#[pallet::weight(T::WeightInfo::register_validator())]
		pub fn register_validator(
			origin: OriginFor<T>,
			subnet_id: SubnetId,
			model_specialization: Vec<u8>,
			stake_amount: BalanceOf<T>,
		) -> DispatchResult {
			let who = ensure_signed(origin)?;
			let mut subnet = Self::ensure_active_or_pending_subnet(subnet_id)?;

			ensure!(
				!Participants::<T>::contains_key(subnet_id, &who),
				Error::<T>::AlreadyRegistered
			);
			ensure!(
				stake_amount >= T::MinValidatorStake::get(),
				Error::<T>::InsufficientStake
			);

			let spec: BoundedVec<u8, T::MaxModelSpecLen> =
				BoundedVec::try_from(model_specialization)
					.map_err(|_| Error::<T>::ModelSpecTooLong)?;

			T::Currency::reserve(&who, stake_amount)?;

			let now = <frame_system::Pallet<T>>::block_number();
			let info = ParticipantInfo::<T> {
				role: Role::Validator,
				stake: stake_amount,
				reputation: 0,
				model_specialization: spec,
				joined_at: now,
				active: true,
				total_rounds: 0,
				missed_rounds: 0,
				malicious_flags: 0,
			};

			Participants::<T>::insert(subnet_id, &who, info);
			Stakes::<T>::insert(subnet_id, &who, stake_amount);
			SubnetReputation::<T>::insert(subnet_id, &who, 0);

			SubnetMembersStorage::<T>::mutate(subnet_id, |m| {
				let _ = m.validators.try_push(who.clone());
			});

			subnet.last_updated = now;
			Subnets::<T>::insert(subnet_id, subnet);

			Self::deposit_event(Event::ValidatorRegistered {
				subnet_id,
				validator: who.clone(),
				stake: stake_amount,
			});

			Self::maybe_activate_subnet(subnet_id)?;

			Ok(())
		}

		#[pallet::call_index(3)]
		#[pallet::weight(T::WeightInfo::register_aggregator())]
		pub fn register_aggregator(
			origin: OriginFor<T>,
			subnet_id: SubnetId,
			stake_amount: BalanceOf<T>,
		) -> DispatchResult {
			let who = ensure_signed(origin)?;
			let mut subnet = Self::ensure_active_or_pending_subnet(subnet_id)?;

			ensure!(
				!Participants::<T>::contains_key(subnet_id, &who),
				Error::<T>::AlreadyRegistered
			);
			ensure!(
				stake_amount >= T::MinAggregatorStake::get(),
				Error::<T>::InsufficientStake
			);

			T::Currency::reserve(&who, stake_amount)?;

			let now = <frame_system::Pallet<T>>::block_number();
			let info = ParticipantInfo::<T> {
				role: Role::Aggregator,
				stake: stake_amount,
				reputation: 0,
				model_specialization: BoundedVec::default(),
				joined_at: now,
				active: true,
				total_rounds: 0,
				missed_rounds: 0,
				malicious_flags: 0,
			};

			Participants::<T>::insert(subnet_id, &who, info);
			Stakes::<T>::insert(subnet_id, &who, stake_amount);
			SubnetReputation::<T>::insert(subnet_id, &who, 0);

			SubnetMembersStorage::<T>::mutate(subnet_id, |m| {
				let _ = m.aggregators.try_push(who.clone());
			});

			if subnet.aggregator.is_none() {
				subnet.aggregator = Some(who.clone());
			}
			subnet.last_updated = now;
			Subnets::<T>::insert(subnet_id, subnet);

			Self::deposit_event(Event::AggregatorRegistered {
				subnet_id,
				aggregator: who,
				stake: stake_amount,
			});

			Ok(())
		}

		#[pallet::call_index(4)]
		#[pallet::weight(T::WeightInfo::stake_more())]
		pub fn stake_more(
			origin: OriginFor<T>,
			subnet_id: SubnetId,
			additional: BalanceOf<T>,
		) -> DispatchResult {
			let who = ensure_signed(origin)?;
			ensure!(!additional.is_zero(), Error::<T>::InsufficientStake);

			Participants::<T>::try_mutate(subnet_id, &who, |maybe_info| -> DispatchResult {
				let info = maybe_info.as_mut().ok_or(Error::<T>::NotRegistered)?;
				T::Currency::reserve(&who, additional)?;
				info.stake = info.stake.checked_add(&additional).ok_or(Error::<T>::Overflow)?;
				Ok(())
			})?;

			Stakes::<T>::mutate(subnet_id, &who, |stake| {
				*stake = stake.saturating_add(additional);
			});

			let new_stake = Stakes::<T>::get(subnet_id, &who);
			Self::deposit_event(Event::StakeIncreased {
				subnet_id,
				who,
				new_stake,
			});

			Ok(())
		}

		#[pallet::call_index(5)]
		#[pallet::weight(T::WeightInfo::unstake())]
		pub fn unstake(
			origin: OriginFor<T>,
			subnet_id: SubnetId,
			amount: BalanceOf<T>,
		) -> DispatchResult {
			let who = ensure_signed(origin)?;
			ensure!(!amount.is_zero(), Error::<T>::InsufficientStake);

			let mut info =
				Participants::<T>::get(subnet_id, &who).ok_or(Error::<T>::NotRegistered)?;
			ensure!(info.active, Error::<T>::StillActiveInRound);

			let current_stake = Stakes::<T>::get(subnet_id, &who);
			ensure!(current_stake >= amount, Error::<T>::InsufficientStake);

			let remaining = current_stake.checked_sub(&amount).ok_or(Error::<T>::Overflow)?;

			let min_required = match info.role {
				Role::Trainer => T::MinTrainerStake::get(),
				Role::Validator => T::MinValidatorStake::get(),
				Role::Aggregator => T::MinAggregatorStake::get(),
			};
			if remaining < min_required {
				info.active = false;
			}

			Participants::<T>::insert(subnet_id, &who, info);
			Stakes::<T>::insert(subnet_id, &who, remaining);

			let now = <frame_system::Pallet<T>>::block_number();
			let unlock_block = now + T::UnstakeLockBlocks::get();
			PendingUnstakes::<T>::insert(
				subnet_id,
				&who,
				PendingUnstake::<T> { amount, unlock_block },
			);

			Self::deposit_event(Event::StakeUnstaked {
				subnet_id,
				who,
				amount,
				unlock_block,
			});

			Ok(())
		}

		#[pallet::call_index(6)]
		#[pallet::weight(T::WeightInfo::withdraw_unstaked())]
		pub fn withdraw_unstaked(
			origin: OriginFor<T>,
			subnet_id: SubnetId,
		) -> DispatchResult {
			let who = ensure_signed(origin)?;
			let pending =
				PendingUnstakes::<T>::get(subnet_id, &who).ok_or(Error::<T>::NoPendingUnstake)?;

			let now = <frame_system::Pallet<T>>::block_number();
			ensure!(now >= pending.unlock_block, Error::<T>::UnstakeLocked);

			T::Currency::unreserve(&who, pending.amount);
			PendingUnstakes::<T>::remove(subnet_id, &who);

			Self::deposit_event(Event::StakeWithdrawn {
				subnet_id,
				who,
				amount: pending.amount,
			});

			Ok(())
		}

		#[pallet::call_index(7)]
		#[pallet::weight(T::WeightInfo::start_round())]
		pub fn start_round(
			origin: OriginFor<T>,
			subnet_id: SubnetId,
			initial_global_model_hash: HashOf<T>,
			update_deadline: BlockNumberFor<T>,
			validation_deadline: BlockNumberFor<T>,
		) -> DispatchResult {
			let who = ensure_signed(origin)?;
			Subnets::<T>::try_mutate(subnet_id, |maybe_subnet| -> DispatchResult {
				let subnet = maybe_subnet.as_mut().ok_or(Error::<T>::SubnetNotFound)?;
				ensure!(subnet.status == SubnetStatus::Active, Error::<T>::SubnetNotActive);

				let is_owner = subnet.owner == who;
				let is_agg = subnet.aggregator.as_ref().map(|a| a == &who).unwrap_or(false);
				ensure!(is_owner || is_agg, Error::<T>::NotAggregator);

				let reward_per_round = T::RewardPerRound::get();
				ensure!(subnet.reward_pool >= reward_per_round, Error::<T>::NoRewardPool);

				let current_round = CurrentRound::<T>::get(subnet_id);
				if current_round != 0 {
					if let Some(rs) = RoundInfo::<T>::get(subnet_id, current_round) {
						ensure!(
							matches!(rs.status, RoundStatus::Completed | RoundStatus::Idle),
							Error::<T>::RoundAlreadyActive
						);
					}
				}

				subnet.reward_pool = subnet
					.reward_pool
					.checked_sub(&reward_per_round)
					.ok_or(Error::<T>::Overflow)?;
				subnet.global_model_hash = Some(initial_global_model_hash);
				subnet.round = current_round + 1;
				subnet.last_updated = <frame_system::Pallet<T>>::block_number();

				let round = subnet.round;
				CurrentRound::<T>::insert(subnet_id, round);
				RoundInfo::<T>::insert(
					subnet_id,
					round,
					RoundState::<T> {
						status: RoundStatus::CollectingUpdates,
						start_block: <frame_system::Pallet<T>>::block_number(),
						update_deadline,
						validation_deadline,
						aggregated_model_hash: None,
						total_updates: 0,
						total_validations: 0,
					},
				);

				Self::deposit_event(Event::RoundStarted {
					subnet_id,
					round,
					global_model_hash: initial_global_model_hash,
				});

				Ok(())
			})
		}

		#[pallet::call_index(8)]
		#[pallet::weight(T::WeightInfo::submit_model_update())]
		pub fn submit_model_update(
			origin: OriginFor<T>,
			subnet_id: SubnetId,
			round: RoundNumber,
			update_hash: HashOf<T>,
			commitment: HashOf<T>,
			num_samples: u32,
			loss: u64,
			accuracy: u64,
		) -> DispatchResult {
			let who = ensure_signed(origin)?;

			let info =
				Participants::<T>::get(subnet_id, &who).ok_or(Error::<T>::NotRegistered)?;
			ensure!(matches!(info.role, Role::Trainer), Error::<T>::RoleMismatch);
			ensure!(info.active, Error::<T>::SubnetNotActive);

			let mut rs =
				RoundInfo::<T>::get(subnet_id, round).ok_or(Error::<T>::RoundNotFound)?;
			ensure!(
				matches!(rs.status, RoundStatus::CollectingUpdates),
				Error::<T>::RoundNotCollecting
			);

			let now = <frame_system::Pallet<T>>::block_number();
			ensure!(now <= rs.update_deadline, Error::<T>::UpdateDeadlinePassed);

			ensure!(
				!ModelCommits::<T>::contains_key((subnet_id, round, &who)),
				Error::<T>::AlreadySubmittedUpdate
			);

			ModelCommits::<T>::insert(
				(subnet_id, round, &who),
				ModelCommit::<T> {
					update_hash,
					commitment,
					submitted_at: now,
					num_samples,
					local_loss: loss,
					local_accuracy: accuracy,
				},
			);

			rs.total_updates = rs.total_updates.saturating_add(1);
			RoundInfo::<T>::insert(subnet_id, round, rs);

			Participants::<T>::mutate(subnet_id, &who, |maybe_info| {
				if let Some(ref mut p) = maybe_info {
					p.total_rounds = p.total_rounds.saturating_add(1);
				}
			});

			Self::deposit_event(Event::ModelUpdateSubmitted {
				subnet_id,
				round,
				trainer: who,
			});

			Ok(())
		}

		#[pallet::call_index(9)]
		#[pallet::weight(T::WeightInfo::submit_validation())]
		pub fn submit_validation(
			origin: OriginFor<T>,
			subnet_id: SubnetId,
			round: RoundNumber,
			trainer: AccountIdOf<T>,
			is_valid: bool,
			score: u32,
			evidence_hash: Option<HashOf<T>>,
		) -> DispatchResult {
			let who = ensure_signed(origin)?;

			let info =
				Participants::<T>::get(subnet_id, &who).ok_or(Error::<T>::NotRegistered)?;
			ensure!(matches!(info.role, Role::Validator), Error::<T>::RoleMismatch);
			ensure!(info.active, Error::<T>::SubnetNotActive);

			let mut rs =
				RoundInfo::<T>::get(subnet_id, round).ok_or(Error::<T>::RoundNotFound)?;

			let now = <frame_system::Pallet<T>>::block_number();
			if now > rs.update_deadline && matches!(rs.status, RoundStatus::CollectingUpdates) {
				rs.status = RoundStatus::ValidatingUpdates;
			}

			ensure!(
				matches!(rs.status, RoundStatus::ValidatingUpdates),
				Error::<T>::RoundNotValidating
			);
			ensure!(now <= rs.validation_deadline, Error::<T>::ValidationDeadlinePassed);

			ensure!(
				ModelCommits::<T>::contains_key((subnet_id, round, &trainer)),
				Error::<T>::RoundNotFound
			);

			ValidationCommits::<T>::insert(
				(subnet_id, round, &who, &trainer),
				Validation::<T> {
					is_valid,
					score,
					evidence_hash,
					submitted_at: now,
				},
			);

			rs.total_validations = rs.total_validations.saturating_add(1);
			RoundInfo::<T>::insert(subnet_id, round, rs);

			Self::deposit_event(Event::ValidationSubmitted {
				subnet_id,
				round,
				validator: who,
				trainer,
			});

			Ok(())
		}

		#[pallet::call_index(10)]
		#[pallet::weight(T::WeightInfo::finalize_round())]
		pub fn finalize_round(
			origin: OriginFor<T>,
			subnet_id: SubnetId,
			round: RoundNumber,
			aggregated_model_hash: HashOf<T>,
		) -> DispatchResult {
			let _ = ensure_signed(origin)?;

			ensure!(
				aggregated_model_hash != HashOf::<T>::default(),
				Error::<T>::InvalidHash
			);

			let mut rs =
				RoundInfo::<T>::get(subnet_id, round).ok_or(Error::<T>::RoundNotFound)?;

			let now = <frame_system::Pallet<T>>::block_number();
			if now > rs.validation_deadline && matches!(rs.status, RoundStatus::ValidatingUpdates) {
				rs.status = RoundStatus::Finalizing;
			}
			ensure!(
				matches!(rs.status, RoundStatus::ValidatingUpdates | RoundStatus::Finalizing),
				Error::<T>::RoundNotValidating
			);

			let total_reward = T::RewardPerRound::get();
			let pallet_account = Self::account_id();

			Self::reward_distribution(
				subnet_id,
				round,
				aggregated_model_hash,
				total_reward,
				&pallet_account,
			)?;

			rs.status = RoundStatus::Completed;
			rs.aggregated_model_hash = Some(aggregated_model_hash);
			RoundInfo::<T>::insert(subnet_id, round, rs);

			Subnets::<T>::mutate(subnet_id, |maybe_subnet| {
				if let Some(ref mut s) = maybe_subnet {
					s.global_model_hash = Some(aggregated_model_hash);
					s.last_updated = now;
				}
			});

			Self::deposit_event(Event::RoundFinalized {
				subnet_id,
				round,
				aggregated_model_hash,
				total_reward,
			});

			Ok(())
		}
	}

	impl<T: Config> Pallet<T> {
		pub fn account_id() -> AccountIdOf<T> {
			T::PalletId::get().into_account_truncating()
		}

		fn ensure_active_or_pending_subnet(subnet_id: SubnetId) -> Result<Subnet<T>, Error<T>> {
			let subnet = Subnets::<T>::get(subnet_id).ok_or(Error::<T>::SubnetNotFound)?;
			ensure!(
				!matches!(subnet.status, SubnetStatus::Terminated),
				Error::<T>::SubnetTerminated
			);
			Ok(subnet)
		}

		fn maybe_activate_subnet(subnet_id: SubnetId) -> DispatchResult {
			Subnets::<T>::try_mutate(subnet_id, |maybe_subnet| -> DispatchResult {
				let subnet = maybe_subnet.as_mut().ok_or(Error::<T>::SubnetNotFound)?;
				if !matches!(subnet.status, SubnetStatus::Pending) {
					return Ok(());
				}

				let members = SubnetMembersStorage::<T>::get(subnet_id);
				let trainer_count = members.trainers.len() as u32;
				let validator_count = members.validators.len() as u32;
				let has_aggregator = !members.aggregators.is_empty();

				if trainer_count >= subnet.min_trainers
					&& validator_count >= subnet.min_validators
					&& has_aggregator
				{
					subnet.status = SubnetStatus::Active;
					subnet.last_updated = <frame_system::Pallet<T>>::block_number();
					Self::deposit_event(Event::SubnetActivated { subnet_id });
				}

				Ok(())
			})
		}

		fn reward_distribution(
			subnet_id: SubnetId,
			round: RoundNumber,
			_aggregated_model_hash: HashOf<T>,
			total_reward: BalanceOf<T>,
			pallet_account: &AccountIdOf<T>,
		) -> DispatchResult {
			let members = SubnetMembersStorage::<T>::get(subnet_id);
			let trainers: Vec<AccountIdOf<T>> = members.trainers.into_inner();
			let validators: Vec<AccountIdOf<T>> = members.validators.into_inner();
			let aggregators: Vec<AccountIdOf<T>> = members.aggregators.into_inner();

			let total_validators = validators.len() as u32;
			if total_validators > 0 {
				let participated: u32 = validators
					.iter()
					.map(|v| {
						let any = trainers.iter().any(|t| {
							ValidationCommits::<T>::contains_key((subnet_id, round, v, t))
						});
						if any {
							1
						} else {
							0
						}
					})
					.sum();
				let required =
					(total_validators * T::ValidationQuorumPercent::get() as u32 + 99) / 100;
				ensure!(participated >= required, Error::<T>::QuorumNotReached);
			}

			let trainers_share: u32 = 60;
			let validators_share: u32 = 20;
			let aggregators_share: u32 = 10;
			let owner_share: u32 = 10;
			let denom: u32 =
				trainers_share + validators_share + aggregators_share + owner_share;

			let trainers_pool = total_reward * trainers_share.into() / denom.into();
			let validators_pool = total_reward * validators_share.into() / denom.into();
			let aggregators_pool = total_reward * aggregators_share.into() / denom.into();
			let owner_pool = total_reward
				.saturating_sub(trainers_pool.saturating_add(validators_pool).saturating_add(
					aggregators_pool,
				));

			let mut trainer_weights: Vec<(AccountIdOf<T>, u128)> = Vec::new();
			let mut total_weight: u128 = 0;

			for trainer in &trainers {
				let mut sum_scores: u64 = 0;
				let mut count_scores: u64 = 0;
				let mut malicious_votes: u32 = 0;

				for v in &validators {
					if let Some(val) =
						ValidationCommits::<T>::get((subnet_id, round, v, trainer))
					{
						count_scores = count_scores.saturating_add(1);
						if val.is_valid {
							sum_scores =
								sum_scores.saturating_add(val.score as u64);
						} else {
							malicious_votes =
								malicious_votes.saturating_add(1);
						}
					}
				}

				if malicious_votes > 0 && malicious_votes as u64 * 2 >= count_scores.max(1) {
					Self::slash_participant(subnet_id, trainer, 1)?;
					continue;
				}

				if count_scores == 0 {
					continue;
				}

				let avg_score: u64 = sum_scores / count_scores;
				if avg_score == 0 {
					continue;
				}

				let rep: u32 = SubnetReputation::<T>::get(subnet_id, trainer);
				let stake = Stakes::<T>::get(subnet_id, trainer);

				let stake_u128: u128 = stake.saturated_into::<u128>();
				let rep_u128: u128 = rep as u128;
				let score_u128: u128 = avg_score as u128;

				let weight = stake_u128
					.saturating_mul(1 + rep_u128)
					.saturating_mul(score_u128);

				if weight > 0 {
					trainer_weights.push((trainer.clone(), weight));
					total_weight = total_weight.saturating_add(weight);
				}
			}

			if total_weight > 0 {
				for (trainer, w) in &trainer_weights {
					let reward_u128 =
						(trainers_pool.saturated_into::<u128>() * *w) / total_weight;
					let reward: BalanceOf<T> = reward_u128.saturated_into();

					if !reward.is_zero() {
						T::Currency::transfer(
							pallet_account,
							trainer,
							reward,
							ExistenceRequirement::KeepAlive,
						)?;
					}

					let mut rep = SubnetReputation::<T>::get(subnet_id, trainer);
					rep = rep.saturating_add(1);
					SubnetReputation::<T>::insert(subnet_id, trainer, rep);
					Self::deposit_event(Event::ReputationUpdated {
						subnet_id,
						who: trainer.clone(),
						new_reputation: rep,
					});
				}
			}

			if !validators.is_empty() && !validators_pool.is_zero() {
				let per: BalanceOf<T> =
					validators_pool / (validators.len() as u32).into();
				for v in &validators {
					T::Currency::transfer(
						pallet_account,
						v,
						per,
						ExistenceRequirement::KeepAlive,
					)?;
				}
			}

			if !aggregators.is_empty() && !aggregators_pool.is_zero() {
				let per: BalanceOf<T> =
					aggregators_pool / (aggregators.len() as u32).into();
				for a in &aggregators {
					T::Currency::transfer(
						pallet_account,
						a,
						per,
						ExistenceRequirement::KeepAlive,
					)?;
				}
			}

			if let Some(subnet) = Subnets::<T>::get(subnet_id) {
				if !owner_pool.is_zero() {
					T::Currency::transfer(
						pallet_account,
						&subnet.owner,
						owner_pool,
						ExistenceRequirement::KeepAlive,
					)?;
				}
			}

			Ok(())
		}

		fn slash_participant(
			subnet_id: SubnetId,
			who: &AccountIdOf<T>,
			reason: u8,
		) -> DispatchResult {
			let mut info =
				Participants::<T>::get(subnet_id, who).ok_or(Error::<T>::NotRegistered)?;
			let stake = Stakes::<T>::get(subnet_id, who);
			if stake.is_zero() {
				return Ok(());
			}

			let slash_amount = stake / 2u32.into();
			if slash_amount.is_zero() {
				return Ok(());
			}

			// `slash_reserved` returns a `NegativeImbalance`; we only care about
			// the amount we intended to slash, which is `slash_amount`.
			let (_imbalance, _remaining) = T::Currency::slash_reserved(who, slash_amount);
			let new_stake = stake.saturating_sub(slash_amount);
			Stakes::<T>::insert(subnet_id, who, new_stake);

			info.stake = new_stake;
			info.malicious_flags = info.malicious_flags.saturating_add(1);
			if info.malicious_flags >= 3u32 {
				info.active = false;
			}
			Participants::<T>::insert(subnet_id, who, info);

			Self::deposit_event(Event::ParticipantSlashed {
				subnet_id,
				who: who.clone(),
				amount: slash_amount,
				reason,
			});

			Ok(())
		}
	}
}

