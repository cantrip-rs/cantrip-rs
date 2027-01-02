use cantrip_api::*;
use cantrip_oracle as oracle;

/// "You can't cast creature spells." (CR 101.2, 601.3): its controller alone (ruling 2004-10-04), judged of the spell as it
/// would be cast, so an Adventure of a creature card is no creature spell; every spell with the type Creature is one
/// (ruling 2008-04-01).
fn you_cant_cast_creature_spells(q: &dyn Query, asker: &Asker, player: PlayerId, spell: ObjectId) -> bool {
    player != asker.controller || !q.chars(spell).is(CardType::Creature)
}

pub static CARD: CardDef = CardDef { spell_rules: &[you_cant_cast_creature_spells], ..oracle::STEEL_GOLEM };
