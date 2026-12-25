use cantrip_api::*;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// "Enchanted player can't cast more than one spell each turn." (CR 101.2, 601.3): a spell they cast before this Aura was attached to
/// them counts, for the history has it.
fn one_spell_each_turn(q: &dyn Query, asker: &Asker, player: PlayerId, _: Zone) -> bool {
    q.obj(asker.source).attached_player != Some(player) || q.history().casts_by(player).next().is_none()
}

pub static CARD: CardDef = CardDef { enchant: Some(targets::PLAYER), cast_rules: &[one_spell_each_turn], ..oracle::CURSE_OF_EXHAUSTION };
