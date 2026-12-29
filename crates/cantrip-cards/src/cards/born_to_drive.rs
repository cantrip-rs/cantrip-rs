use cantrip_api::*;
use cantrip_mechanics::{attach, lands, targets, tokens};
use cantrip_oracle as oracle;

fn enchanted_permanent_if_creature(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    attach::attached_object(q, source, affected, so_far) && so_far.is(CardType::Creature)
}

/// "Gets +1/+1 for each creature and/or Vehicle you control" (CR 613.4c): each permanent of the Aura's controller that is
/// either, once, a Vehicle that is a creature too.
fn plus_one_per_creature_and_or_vehicle(view: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    let n = lands::count_you_control(view, source, &|c| c.is(CardType::Creature) || c.has_subtype(Subtype::Vehicle));
    chars.power = chars.power.map(|v| v + n);
    chars.toughness = chars.toughness.map(|v| v + n);
}

fn create_two_pilots(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::PILOT, 2)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    enchant: Some(targets::ARTIFACT_OR_CREATURE),
    statics: &[static_ability(
        Layer::PtModify,
        enchanted_permanent_if_creature,
        plus_one_per_creature_and_or_vehicle,
        "As long as enchanted permanent is a creature, it gets +1/+1 for each creature and/or Vehicle you control.",
    )],
    abilities: &[ability(
        cost("{2}{W}").and(DISCARD_THIS),
        create_two_pilots,
        "Channel \u{2014} {2}{W}, Discard this card: Create two 1/1 colorless Pilot creature tokens with \"This token crews Vehicles as though its power were 2 greater.\"",
    )
    .from(ZoneKind::Hand)],
    ..oracle::BORN_TO_DRIVE
};

pub static EXTRA: &[&CardDef] = &[&tokens::PILOT];
