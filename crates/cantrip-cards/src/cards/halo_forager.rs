use cantrip_api::*;
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_mechanics::{effects, select, targets};
use cantrip_oracle as oracle;

static PAY_X: Question = Question::new(
    "MayCast",
    "pay {X}?",
    "When you do, you may cast target instant or sorcery card with mana value X from a graveyard without paying its mana cost",
    "Pay {cost}",
    "Don't pay",
)
.no_default();

/// "You may pay {X}. When you do, ..." (CR 107.3f, 603.12): X is chosen and paid as the ability resolves, 0 included, and the
/// reflexive ability carries it, its target chosen as it goes on the stack.
fn pay_x(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::may_pay_x_then_when_you_do(g, item, &CARD, &PAY_X, Target::None)
}

/// "With mana value X" (CR 202.3, 601.2c): the reflexive ability's counted X, which a target filter cannot read (only an
/// announced X, CR 107.3a). It is asked as a rule of the targets together, which the rules give the slot's count.
fn mana_value_of_the_x_paid(q: &dyn Query, choice: &Choice, x: u32) -> Verdict {
    Verdict::each(choice, |card| q.mana_value(card) == x)
}

fn all_with_the_mana_value(q: &dyn Query, choice: &Choice, x: u32) -> Vec<ObjectId> {
    choice.candidates.iter().copied().filter(|&card| q.mana_value(card) == x).collect()
}

const MANA_VALUE_X: Part = select::set_part(
    &(mana_value_of_the_x_paid as SelectFn),
    &(all_with_the_mana_value as select::LargestFn),
    TargetSpec::COUNTED,
    "with mana value {n}",
);

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        pay_x,
        "When this creature enters, you may pay {X}. When you do, you may cast target instant or sorcery card with mana value X from a graveyard without paying its mana cost. If that spell would be put into a graveyard, exile it instead.",
    )],
    delayed: &[delayed_trigger(
        effects::may_cast_first_target_free_exiling_it,
        "When you do, you may cast target instant or sorcery card with mana value X from a graveyard without paying its mana cost. If that spell would be put into a graveyard, exile it instead.",
    )
    .targets(&[targets::INSTANT_OR_SORCERY_IN_A_GRAVEYARD.together(MANA_VALUE_X)])],
    ..oracle::HALO_FORAGER
};
