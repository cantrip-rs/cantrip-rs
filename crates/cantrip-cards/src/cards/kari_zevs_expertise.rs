use cantrip_api::*;
use cantrip_mechanics::{choose, effects, targets};
use cantrip_oracle as oracle;

/// "Gain control of target creature or Vehicle until end of turn. Untap it. It gains haste until end of turn. You may cast a
/// spell with mana value 2 or less from your hand without paying its mana cost." The steal, untap and haste are the shared
/// until-end-of-turn control effect (CR 611.2b, 701.26a); then the free cast, which is the same as Rishkar's Expertise's
/// with the mana value limit at 2 instead of 5: a card in hand with mana value 2 or less, cast for no mana during the
/// resolution with its timing waived (CR 118.9a, 608.2g), and judged by its mana value (CR 202.3).
fn steal_then_cast(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::gain_control_untap_haste_until_end_of_turn(g, item)?;
    g.end_sentence();
    choose::may_cast_from_hand_free(g, item.controller, item.object, "", |_, _, way| way.mana_value <= 2)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE_OR_VEHICLE], steal_then_cast),
    ..oracle::KARI_ZEVS_EXPERTISE
};
