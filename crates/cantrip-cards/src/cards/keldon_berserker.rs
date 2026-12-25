use cantrip_api::*;
use cantrip_mechanics::{card_types, effects, triggers::THIS_ATTACKS, untapped_you_control};
use cantrip_oracle as oracle;

/// "if you control no untapped lands" (CR 603.4): an intervening "if", asked as the attack is declared and again as it resolves.
fn you_control_no_untapped_lands(q: &dyn Query, asker: &Asker) -> bool {
    !q.permanents_of(asker.controller).into_iter().any(|id| untapped_you_control::<{ card_types(&[CardType::Land]) }>(q, asker, id))
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ATTACKS,
        effects::this_gets::<3, 0>,
        "Whenever this creature attacks, if you control no untapped lands, it gets +3/+0 until end of turn.",
    )
    .condition(you_control_no_untapped_lands)],
    ..oracle::KELDON_BERSERKER
};
