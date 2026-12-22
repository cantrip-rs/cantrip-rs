use cantrip_api::*;
use cantrip_mechanics::bushido;
use cantrip_oracle as oracle;

/// "Samurai spells you cast" (CR 118.9, 601.2b): the face being cast, Samurai read through this card's words (CR 612).
fn samurai_spells_you_cast(q: &dyn Query, asker: &Asker, spell: ObjectId, player: PlayerId) -> bool {
    player == asker.controller && q.chars(spell).has_subtype(q.words(asker.source).subtype(Subtype::Samurai))
}

pub static CARD: CardDef = CardDef {
    abilities: &[bushido::trigger::<1>("Bushido 1 (Whenever this creature blocks or becomes blocked, it gets +1/+1 until end of turn.)")],
    spell_alternatives: &[SpellAlternative { text: "Pay {X}, its mana value", applies: samurai_spells_you_cast, cost: InsteadOfManaCost::XIsManaValue, flash: false, kind: WayKind::Other }],
    ..oracle::KENTARO_THE_SMILING_CAT
};
