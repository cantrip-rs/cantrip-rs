use cantrip_api::*;
use cantrip_oracle as oracle;

/// "Players can't cast spells that share a color with the spell most recently cast this turn." (CR 101.2, 105.2, 601.3): any player's
/// spell, judged as it would be cast, against the last one cast this turn by anyone, before this enchantment entered too, as that
/// spell was when it was cast, wherever it is now. The first spell of a turn is stopped by nothing, and a colorless one neither stops a
/// spell nor is stopped.
fn shares_no_color_with_the_last_spell(q: &dyn Query, _: &Asker, _: PlayerId, spell: ObjectId) -> bool {
    !q.history().casts().last().is_some_and(|last| last.chars(q).colors.intersects(q.chars(spell).colors))
}

pub static CARD: CardDef = CardDef { spell_rules: &[shares_no_color_with_the_last_spell], ..oracle::MANA_MAZE };
