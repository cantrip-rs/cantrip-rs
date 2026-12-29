use cantrip_api::*;
use cantrip_oracle as oracle;

/// "You may pay {0} rather than pay the mana cost for Zombie creature spells you cast": an alternative cost a static ability
/// gives (CR 118.9, 601.2b) to the Zombie creature spells its controller casts, from wherever they cast them, judged on the
/// face being cast, "Zombie" read through this card's words (CR 612). It is the one alternative cost of that cast (CR 118.9a);
/// additional costs, and what increases the cost, are still paid (CR 118.9d, 601.2f); X is 0 (CR 107.3b).
fn zombie_creature_spells_you_cast(q: &dyn Query, asker: &Asker, spell: ObjectId, player: PlayerId) -> bool {
    let chars = q.chars(spell);
    player == asker.controller && chars.is(CardType::Creature) && chars.has_subtype(q.words(asker.source).subtype(Subtype::Zombie))
}

pub static CARD: CardDef = CardDef {
    spell_alternatives: &[SpellAlternative {
        text: "You may pay {0} rather than pay the mana cost for Zombie creature spells you cast.",
        applies: zombie_creature_spells_you_cast,
        cost: InsteadOfManaCost::Mana(ManaCost::ZERO),
        flash: false,
        ..SpellAlternative::PLAIN
    }],
    ..oracle::ROOFTOP_STORM
};
