use cantrip_api::*;
use cantrip_oracle as oracle;

fn any_spell(_: &dyn Query, _: &Asker, _: ObjectId) -> bool {
    true
}

fn nonland_permanent(q: &dyn Query, _: &Asker, id: ObjectId) -> bool {
    !q.chars(id).is(CardType::Land)
}

/// "You may look at the top card of your library any time" (CR 401.5). "You may cast spells from the top of your library by
/// sacrificing a nonland permanent in addition to paying their other costs" (CR 601.3, 118.8): at the time each spell's own
/// type allows, and never a land (CR 305.9). The enchantment itself is a nonland permanent and may be the one sacrificed.
pub static CARD: CardDef = CardDef {
    play_rules: &[PlayRule::LookAtLibraryTop, PlayRule::LibraryTopSpellsFor(any_spell, sacrifice(1, nonland_permanent))],
    ..oracle::INTO_THE_PIT
};
