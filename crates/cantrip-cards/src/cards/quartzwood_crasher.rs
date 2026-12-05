use cantrip_api::*;
use cantrip_mechanics::tokens;
use cantrip_mechanics::triggers::creature_you_control_deals_combat_damage_to_player;
use cantrip_oracle as oracle;

/// The X/X green Dinosaur Beast creature token with trample (CR 111.4, 702.19): the generic definition, 0/0, its size
/// given as it is made (`create_sized`).
pub static DINOSAUR_BEAST: CardDef = CardDef {
    colors: Some(ColorSet::of(Color::Green)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(0),
    toughness: Some(0),
    keywords: Keywords::of(&[Keyword::Trample]),
    text: "Trample",
    ..token!(Dinosaur Beast)
};

/// "Whenever one or more creatures you control with trample deal combat damage to a player" (CR 510.2, 603.2c, 702.19):
/// a creature you control dealing combat damage to a player, with trample as the layers give it to the creature as it
/// dealt the damage (the second ruling: the Crasher counts itself only while it still has trample). Written with
/// `.sums_per_subject()`, it triggers once for each player the batch damaged, and only those creatures' damage is added up.
fn creature_you_control_with_trample_deals_combat_damage_to_player(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::Damage { source, .. } if q.chars(*source).has(Keyword::Trample) => creature_you_control_deals_combat_damage_to_player(q, me, event),
        _ => None,
    }
}

/// "Create an X/X green Dinosaur Beast creature token with trample, where X is the amount of damage those creatures dealt to
/// that player" (CR 111.4, 510.2, 603.2c): the combat damage the tramplers of one batch dealt to that player, added up
/// (`matched_damage_amount`) - not their damage to creatures or planeswalkers, nor any other creature's. The token is X/X as
/// it is made (CR 707.2), and as this card's text now says it (CR 612.4).
fn create_dinosaur_beast(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let size = item.matched_damage_amount() as i32;
    tokens::create_sized(g, item.object, item.controller, &DINOSAUR_BEAST, (size, size), 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::DAMAGE, creature_you_control_with_trample_deals_combat_damage_to_player),
        create_dinosaur_beast,
        "Whenever one or more creatures you control with trample deal combat damage to a player, create an X/X green Dinosaur Beast creature token with trample, where X is the amount of damage those creatures dealt to that player.",
    )
    .sums_per_subject()
    .damage_amount()],
    ..oracle::QUARTZWOOD_CRASHER
};

pub static EXTRA: &[&CardDef] = &[&DINOSAUR_BEAST];
