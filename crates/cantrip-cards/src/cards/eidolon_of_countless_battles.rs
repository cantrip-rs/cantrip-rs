use cantrip_api::*;
use cantrip_mechanics::bestow;
use cantrip_oracle as oracle;

/// "+1/+1 for each creature you control and +1/+1 for each Aura you control" (CR 613.4c): "you" is this permanent's controller,
/// whoever controls the enchanted creature. This permanent counts itself, as a creature or as an Aura: a permanent with bestow is
/// never both (the ruling). A permanent that is a creature and an Aura some other way counts for each.
fn plus_one_for_each_creature_and_each_aura_you_control(q: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    let aura = q.words(source).subtype(Subtype::Aura);
    let you = q.controller(source);
    let mut n = 0;
    for &id in q.state().battlefield().iter().filter(|&&id| q.controller(id) == you) {
        let c = q.chars(id);
        n += i32::from(c.is(CardType::Creature)) + i32::from(c.has_subtype(aura));
    }
    chars.power = chars.power.map(|v| v + n);
    chars.toughness = chars.toughness.map(|v| v + n);
}

/// Bestow {2}{W}{W} (CR 702.103): the Aura form, whose own "this creature" half has no power or toughness to change.
pub static BESTOWED: CardDef = bestow::bestowed(oracle::EIDOLON_OF_COUNTLESS_BATTLES);

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::PtModify,
        bestow::itself_or_enchanted_creature,
        plus_one_for_each_creature_and_each_aura_you_control,
        "This creature and enchanted creature each get +1/+1 for each creature you control and +1/+1 for each Aura you control.",
    )],
    bestow: Some(&BESTOWED),
    bestow_cost: mana("{2}{W}{W}"),
    ..oracle::EIDOLON_OF_COUNTLESS_BATTLES
};

pub static EXTRA: &[&CardDef] = &[&BESTOWED];
