use cantrip_api::*;
use cantrip_mechanics::{effects, statics, targets, triggers};
use cantrip_oracle as oracle;

/// "Players can't cast spells with the same name as the exiled card" (CR 101.2, 601.3, 607.2a): any player, the spell judged by
/// its name as it would be cast. A split card in exile has both its names (CR 709.4b). Once the card has left exile no name is
/// forbidden.
fn not_named_as_the_exiled_card(q: &dyn Query, asker: &Asker, _: PlayerId, spell: ObjectId) -> bool {
    !statics::spell_named_as_a_card_exiled_with(q, asker, spell)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        effects::exile_first_target_with_this,
        "Imprint \u{2014} When this enchantment enters, exile target nonland permanent.",
    )
    .targets(&[targets::NONLAND_PERMANENT])],
    spell_rules: &[not_named_as_the_exiled_card],
    ..oracle::EXCLUSION_RITUAL
};
