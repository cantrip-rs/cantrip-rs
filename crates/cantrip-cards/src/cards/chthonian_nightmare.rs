use cantrip_api::*;
use cantrip_mechanics::{effects, targets, targets::filters, triggers};
use cantrip_oracle as oracle;

/// "Pay X {E}, Sacrifice a creature, Return this enchantment to its owner's hand" (CR 107.14, 118.3): X is announced, and the
/// target is a creature card with mana value X chosen before any cost is paid (CR 601.2b-c, 601.2h), so the creature sacrificed
/// for it is not in the graveyard to be targeted.
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::THIS_ENTERS, effects::you_get_energy::<3>, "When this enchantment enters, you get {E}{E}{E} (three energy counters)."),
        ability(pay_x_energy().and(sacrifice(1, filters::creature)).and(RETURN_THIS), effects::return_first_target_to_battlefield, "Pay X {E}, Sacrifice a creature, Return this enchantment to its owner's hand: Return target creature card with mana value X from your graveyard to the battlefield. Activate only as a sorcery.")
            .targets(&[targets::CREATURE_CARD_IN_YOUR_GRAVEYARD_WITH_MANA_VALUE_X])
            .targets_after_x()
            .sorcery_speed(),
    ],
    ..oracle::CHTHONIAN_NIGHTMARE
};
