use cantrip_api::*;
use cantrip_oracle as oracle;

/// "Each player who has cast a nonartifact spell this turn can't cast additional nonartifact spells." (CR 101.2, 601.3):
/// judged on the spell about to be cast, for its caster. Every earlier cast this turn counts, before the Canonist entered
/// and countered ones too (the rulings); the cast being judged is not yet one of them.
fn one_nonartifact_spell_each_turn(q: &dyn Query, _: &Asker, player: PlayerId, spell: ObjectId) -> bool {
    q.chars(spell).is(CardType::Artifact) || !q.history().casts_by(player).any(|c| c.spell != spell && !c.is(CardType::Artifact))
}

pub static CARD: CardDef = CardDef { spell_rules: &[one_nonartifact_spell_each_turn], ..oracle::ETHERSWORN_CANONIST };
