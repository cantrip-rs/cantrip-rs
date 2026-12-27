use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::statics::{grant_delayed_ability, itself_with_threshold, plus_pt};
use cantrip_mechanics::triggers::{THIS_ATTACKS_OR_BLOCKS, THIS_DIES};
use cantrip_oracle as oracle;

const THRESHOLD: &str =
    "Threshold \u{2014} As long as there are seven or more cards in your graveyard, this creature gets +2/+2 and has \"When this creature dies, you lose 6 life.\"";

/// "Sacrifice it unless you exile a card from your graveyard" (CR 118.12a, 701.21a): the exile is the payment, so with no card in the
/// graveyard it can't be made (CR 118.3) and the creature is sacrificed.
fn sacrifice_unless_exile_from_graveyard(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::sacrifice_this_unless_pay(g, item, exile_from_graveyard(1))
}

/// Threshold (CR 207.2c) is one effect in two layers: the granted ability (CR 613.1f), then +2/+2 (CR 613.4c), which continues it
/// (CR 613.6). The ability is judged as the creature last existed (CR 603.10a), so the threshold must hold just before it dies.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ATTACKS_OR_BLOCKS,
        sacrifice_unless_exile_from_graveyard,
        "Whenever this creature attacks or blocks, sacrifice it unless you exile a card from your graveyard.",
    )],
    delayed: &[triggered(THIS_DIES, effects::you_lose_life::<6>, "When this creature dies, you lose 6 life.")],
    statics: &[
        static_ability(Layer::Ability, itself_with_threshold, grant_delayed_ability, THRESHOLD),
        static_ability(Layer::PtModify, itself_with_threshold, plus_pt::<2, 2>, THRESHOLD).continues(),
    ],
    ..oracle::TREACHEROUS_VAMPIRE
};
