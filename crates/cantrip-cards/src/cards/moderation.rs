use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "You can't cast more than one spell each turn." (CR 101.2, 601.3.) While this enchantment is out, a spell may be cast only
/// when its caster has cast no other spell this turn, one cast before this enchantment entered included. The history holds the
/// spells cast before the one being judged, and a spell is recorded only once it is cast (CR 601.2i), so the spell itself is
/// not among them.
fn allows(q: &dyn Query, _: &Asker, player: PlayerId, spell: ObjectId) -> bool {
    !q.history().casts_by(player).any(|cast| cast.spell != spell)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(triggers::YOU_CAST_A_SPELL, |g, item| effects::draw(g, item, 1), "Whenever you cast a spell, draw a card.")],
    spell_rules: &[allows],
    ..oracle::MODERATION
};
