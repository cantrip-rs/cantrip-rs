use cantrip_api::*;
use cantrip_mechanics::{effects, permanents_with_subtype_you_control, targets, triggers};
use cantrip_oracle as oracle;

/// "Target creature with mana value less than or equal to the number of Vampires you control" (CR 115.1, 202.3): any creature,
/// whoever controls it, with mana value at most that count, taken afresh each time the target is judged (CR 608.2b).
/// "Vampires" is read through this creature's words (CR 612.2).
fn creature_with_mana_value_at_most_vampires_you_control(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    let vampires = || permanents_with_subtype_you_control(q, asker.controller, q.words(asker.source).subtype(Subtype::Vampire));
    matches!(t, Target::Object(id) if targets::permanent(q, id) && q.chars(id).is(CardType::Creature) && q.mana_value(id) as usize <= vampires())
}

/// "When this creature enters, gain control of target creature with mana value less than or equal to the number of Vampires you
/// control until end of turn. Untap that creature. It gains haste until end of turn." (CR 603.1, 613.1b, 611.2a): the count is
/// read again as the ability resolves; nothing at all if the target is no longer legal (CR 608.2b).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        effects::gain_control_untap_haste_until_end_of_turn,
        "When this creature enters, gain control of target creature with mana value less than or equal to the number of Vampires you control until end of turn. Untap that creature. It gains haste until end of turn.",
    )
    .targets(&[target(creature_with_mana_value_at_most_vampires_you_control)])],
    ..oracle::DOMINATING_VAMPIRE
};
