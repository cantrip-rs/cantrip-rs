use cantrip_api::*;
use cantrip_mechanics::{targets, triggers};
use cantrip_oracle as oracle;

/// "Landfall — Whenever a land you control enters, put a +1/+1 counter on target creature. If that land is a Desert, that
/// creature gains vigilance, hexproof, and haste until end of turn" (CR 603.6a, 611.2a, 608.2h): the counter always, the keywords
/// only if the land that entered was a Desert, read from its last known characteristics if it has left (CR 608.2h), in Chani's
/// own words (CR 612). The keywords are for the rest of the turn (CR 611.2a), from Chani as the effect's source.
fn landfall(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    g.add_counters(creature, CounterKind::PlusOne, 1);
    g.end_sentence();
    if let Target::Object(land) = item.subject
        && g.chars(land).has_subtype(g.words(item.object).subtype(Subtype::Desert))
    {
        g.add_effect(
            item.object,
            creature,
            EffectKind::AddKeywords(Keywords::of(&[Keyword::Vigilance, Keyword::Hexproof, Keyword::Haste])),
            Duration::EndOfTurn,
        );
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    // "You may play an additional land on each of your turns" (CR 305.2).
    play_rules: &[PlayRule::ExtraLandPlays(1)],
    abilities: &[triggered(triggers::LANDFALL_ABOUT_THAT_LAND, landfall, "Landfall \u{2014} Whenever a land you control enters, put a +1/+1 counter on target creature. If that land is a Desert, that creature gains vigilance, hexproof, and haste until end of turn.")
        .targets(&[targets::CREATURE])],
    ..oracle::CHANI_BLADE_OF_SIETCH_TABR
};
