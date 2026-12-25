use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "You can't cast more than one spell each turn." (CR 101.2, 601.3.) While this enchantment is out, its controller may cast
/// a spell only when they have cast no other this turn, one cast before this enchantment entered or came under their control
/// included (the ruling); nobody else is limited. The history holds the spells cast before the one being judged, and a spell is
/// recorded only once it is cast (CR 601.2i), so the spell itself is not among them.
fn allows(q: &dyn Query, asker: &Asker, player: PlayerId, spell: ObjectId) -> bool {
    player != asker.controller || !q.history().casts_by(player).any(|cast| cast.spell != spell)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(triggers::YOU_CAST_A_SPELL, |g, item| effects::draw(g, item, 1), "Whenever you cast a spell, draw a card.")],
    spell_rules: &[allows],
    ..oracle::MODERATION
};
