use cantrip_api::*;
use cantrip_mechanics::{tokens, triggers};
use cantrip_oracle as oracle;

/// The 9/9 blue Kraken creature token (CR 111.4).
pub static KRAKEN: CardDef = CardDef {
    colors: Some(ColorSet::of(Color::Blue)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(9),
    toughness: Some(9),
    ..token!(Kraken)
};

/// "Whenever a Kraken, Leviathan, Octopus, or Serpent you control deals combat damage to a player" (CR 510.2, 603.2): once for each
/// such creature and player, however many of the four types it has, the types read through the words of this card's text (CR 612.2).
fn a_sea_creature_you_control_deals_combat_damage(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let Event::Damage { source, .. } = event else { return None };
    let (words, chars) = (q.words(me.source), q.chars(*source));
    [Subtype::Kraken, Subtype::Leviathan, Subtype::Octopus, Subtype::Serpent]
        .into_iter()
        .any(|subtype| chars.has_subtype(words.subtype(subtype)))
        .then(|| triggers::creature_you_control_deals_combat_damage_to_player(q, me, event))
        .flatten()
}

fn create_a_kraken(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &KRAKEN, 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::DAMAGE, a_sea_creature_you_control_deals_combat_damage),
        create_a_kraken,
        "Whenever a Kraken, Leviathan, Octopus, or Serpent you control deals combat damage to a player, create a 9/9 blue Kraken creature token.",
    )],
    ..oracle::SPAWNING_KRAKEN
};

pub static EXTRA: &[&CardDef] = &[&KRAKEN];
