use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "They're 2/2 Horror creatures" (CR 708.2a): what a permanent turned face down by the Harvester is. It has no name, mana cost
/// or text; a card with morph or disguise may still be turned face up for that cost (CR 702.37e, 702.168d).
pub static HORROR: CardDef = CardDef { subtypes: SubtypeSet::of(&[Subtype::Horror]), ..intrinsic::BARE };

fn tapped_nontoken_creature(q: &dyn Query, _: &Asker, t: Target) -> bool {
    matches!(t, Target::Object(id) if targets::permanent(q, id)
        && q.chars(id).is(CardType::Creature)
        && q.obj(id).tapped
        && !q.obj(id).token)
}

/// "Ceremorphosis - ... turn any number of target tapped nontoken creatures face down" (CR 708.2a, 608.2b): those still legal,
/// with their new timestamps in turn order (CR 613.7m). One that is double-faced or face down already stays (CR 708.2b, 712.13).
fn turn_face_down(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let creatures = targets::legal_objects(g, item);
    let creatures = g.timestamp_order(&creatures, NewTimestamp::TurnedFaceDown)?;
    let horror = g.card_id(&HORROR);
    g.turn_face_down(&creatures, horror);
    Ok(())
}

/// "Tap X target creatures. They don't untap during their controllers' next untap steps." (CR 701.26a, 502.3, 611.2a): each
/// target still legal is tapped, one already tapped held all the same.
fn plant_tadpoles(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::tap_targets(g, item)?;
    let creatures = targets::legal_objects(g, item);
    g.end_sentence();
    instruction(g, |g| {
        for creature in creatures {
            g.add_effect(item.object, creature, EffectKind::DoesntUntap, Duration::DuringItsControllersNextUntapStep);
        }
    });
    Ok(())
}

pub static PLANT_TADPOLES: CardDef = CardDef { spell: spell(&[targets::CREATURE.counted()], plant_tadpoles), ..oracle::PLANT_TADPOLES };

pub static CARD: CardDef = CardDef {
    adventure: Some(&PLANT_TADPOLES),
    abilities: &[triggered(
        THIS_ENTERS,
        turn_face_down,
        "Ceremorphosis \u{2014} When this creature enters, turn any number of target tapped nontoken creatures face down. They're 2/2 Horror creatures.",
    )
    .targets(&[target(tapped_nontoken_creature).between(0, TargetSpec::ANY_NUMBER)])],
    ..oracle::ILLITHID_HARVESTER
};

pub static EXTRA: &[&CardDef] = &[&PLANT_TADPOLES, &HORROR];
