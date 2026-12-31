use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Choose one. If this spell was kicked, choose any number instead." (CR 700.2, 702.33a, 608.2c): the number of modes is settled
/// as the kicker is announced; each is chosen once, with its own targets, and followed in printed order.
static MODAL: ModalDef = modes(&[
    mode(effects::target_player_discards::<2>, "Target opponent discards two cards.").targets(&[targets::OPPONENT]),
    mode(effects::return_first_target_to_battlefield, "Return target creature card with mana value 2 or less from your graveyard to the battlefield.")
        .targets(&[targets::CREATURE_CARD_WITH_MANA_VALUE_2_OR_LESS_IN_YOUR_GRAVEYARD]),
    mode(effects::destroy_first_target, "Destroy target creature with mana value 3 or less.")
        .targets(&[target(targets::creature_with_mana_value_at_most::<3>)]),
])
.when_paid(0, 3);

pub static CARD: CardDef = CardDef {
    spell: Some(SpellDef::MODAL),
    modal: Some(&MODAL),
    kicker: kicker(mana("{2}{B}{B}")),
    ..oracle::INSCRIPTION_OF_RUIN
};
