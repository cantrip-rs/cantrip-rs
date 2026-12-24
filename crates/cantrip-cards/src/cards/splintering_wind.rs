use cantrip_api::*;
use cantrip_mechanics::cumulative_upkeep::Payment;
use cantrip_mechanics::{cumulative_upkeep, damage_target, targets, tokens};
use cantrip_oracle as oracle;

/// The 1/1 green Splinter creature token with flying and cumulative upkeep {G} (CR 111.1, 702.24a): no other printed card makes it.
pub static SPLINTER: CardDef = CardDef {
    text: "Flying\nCumulative upkeep {G} (At the beginning of your upkeep, put an age counter on this permanent, then sacrifice it unless you pay its upkeep cost for each age counter on it.)",
    colors: Some(ColorSet::of(Color::Green)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(1),
    toughness: Some(1),
    keywords: Keywords::of(&[Keyword::Flying]),
    abilities: &[cumulative_upkeep!(Payment::Mana(mana("{G}")), "Cumulative upkeep {G} (At the beginning of your upkeep, put an age counter on this permanent, then sacrifice it unless you pay its upkeep cost for each age counter on it.)")],
    ..token!(Splinter)
};

/// "This enchantment deals 1 damage to target creature. Create a 1/1 green Splinter creature token. ... When it leaves the
/// battlefield, it deals 1 damage to you and each creature you control." (CR 120.3, 111.1, 603.7a): the last is no ability of the
/// token's but a delayed one this ability makes, one for each token created, so one that loses its abilities or changes control
/// still damages this ability's controller and theirs.
fn damage_and_make_a_splinter(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    damage_target(g, item, 0, 1);
    g.end_sentence();
    let splinters = tokens::create(g, item.controller, &SPLINTER, 1)?;
    g.end_sentence();
    for splinter in splinters {
        g.delayed_trigger_about(DelayedWhen::AnyOfObjectsLeaves, item.object, item.controller, AbilityRef::delayed(item.ability.card, 0), &[splinter]);
    }
    Ok(())
}

/// "It deals 1 damage to you and each creature you control" (CR 603.10a, 608.2h, 113.7a): dealt by the token as it last existed,
/// all at once, to the creatures there are as this resolves.
fn it_damages_you_and_your_creatures(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(&splinter) = g.event_objects(item).first() else { return Ok(()) };
    let mut hits = vec![(splinter, Target::Player(item.controller), 1)];
    let yours = g.permanents_of(item.controller).into_iter().filter(|&id| g.chars(id).is(CardType::Creature));
    hits.extend(yours.map(|id| (splinter, Target::Object(id), 1)));
    g.damage_together(&hits);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{2}{G}"),
        damage_and_make_a_splinter,
        "{2}{G}: This enchantment deals 1 damage to target creature. Create a 1/1 green Splinter creature token. It has flying and \"Cumulative upkeep {G}.\" When it leaves the battlefield, it deals 1 damage to you and each creature you control. (At the beginning of its controller's upkeep, that player puts an age counter on it, then sacrifices it unless they pay its upkeep cost for each age counter on it.)",
    )
    .targets(&[targets::CREATURE])],
    delayed: &[delayed_trigger(it_damages_you_and_your_creatures, "When it leaves the battlefield, it deals 1 damage to you and each creature you control.")],
    ..oracle::SPLINTERING_WIND
};

pub static EXTRA: &[&CardDef] = &[&SPLINTER];
