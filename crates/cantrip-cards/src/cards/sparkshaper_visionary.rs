use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Target planeswalkers you control" (CR 115.1, 109.5).
fn planeswalker_you_control(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    matches!(t, Target::Object(id) if targets::permanent(q, id) && q.controller(id) == asker.controller && q.chars(id).is(CardType::Planeswalker))
}

/// "Until end of turn, they become 3/3 blue Bird creatures with flying, hexproof, and [the granted ability]." (CR 205.1a, 611.2a, 613.1):
/// Creature replaces their card types, so they are no planeswalkers until the turn ends, Bird is their one creature type and blue their one
/// color; their loyalty counters and abilities stay (the ruling). The colour and type are words of the text (CR 612.2).
fn become_birds(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let words = g.words(item.object);
    let (blue, bird) = (ColorSet::of(words.color(Color::Blue)), words.subtype(Subtype::Bird));
    let planeswalkers = targets::legal_objects(g, item);
    instruction(g, |g| {
        for &permanent in &planeswalkers {
            for kind in [
                EffectKind::SetTypes(TypeSet::of(&[CardType::Creature])),
                EffectKind::LoseAllCreatureTypes,
                EffectKind::AddSubtype(bird),
                EffectKind::SetColors(blue),
                EffectKind::AddKeywords(Keywords::of(&[Keyword::Flying, Keyword::Hexproof])),
                EffectKind::AddAbility(AbilityRef::delayed(item.ability.card, 0)),
                EffectKind::SetPt(3, 3),
            ] {
                g.add_effect(item.object, permanent, kind, Duration::EndOfTurn);
            }
        }
    });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::BEGINNING_OF_YOUR_COMBAT,
        become_birds,
        "At the beginning of combat on your turn, choose any number of target planeswalkers you control. Until end of turn, they become 3/3 blue Bird creatures with flying, hexproof, and \"Whenever this creature deals combat damage to a player, scry 1.\" (They're no longer planeswalkers. Loyalty abilities can still be activated.)",
    )
    .targets(&[target(planeswalker_you_control).between(0, TargetSpec::ANY_NUMBER).labelled("Planeswalkers you control")])],
    delayed: &[triggered(
        triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER,
        effects::scry_one,
        "Whenever this creature deals combat damage to a player, scry 1.",
    )],
    ..oracle::SPARKSHAPER_VISIONARY
};
