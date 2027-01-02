use cantrip_api::*;
use cantrip_mechanics::{animate, commander, fight, targets, Animation};
use cantrip_oracle as oracle;

/// "Until end of turn, any number of target lands you control become 1/1 Elemental creatures with vigilance, indestructible, and
/// haste. They're still lands." (CR 613.1d, 613.4b, 611.2c): one instruction over every target still legal, naming no colors.
fn target_lands_become_elementals(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let elemental = g.words(item.object).subtype(Subtype::Elemental);
    g.one_instruction(&mut |g| {
        for land in targets::legal_objects(g, item) {
            let animation = Animation {
                power: 1,
                toughness: 1,
                colors: None,
                types: TypeSet::NONE,
                subtypes: &[elemental],
                all_creature_types: false,
                replaces_creature_types: false,
                keywords: Keywords::of(&[Keyword::Vigilance, Keyword::Indestructible, Keyword::Haste]),
                ability: None,
            };
            animate(g, item.object, land, &animation, Duration::EndOfTurn);
        }
        Ok(())
    })
}

/// "Choose target creature you don't control. Each creature you control deals damage equal to its power to that creature." (CR
/// 120.3, 608.2b, 608.2h): the creatures you control as this mode resolves, the lands the first made creatures among them, each
/// its own source, all at once.
fn each_creature_you_control_bites(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(victim) = targets::object(g, item, 0) else { return Ok(()) };
    let hits: Vec<(ObjectId, Target, u32)> = g
        .permanents_of(item.controller)
        .into_iter()
        .filter(|&id| g.chars(id).is(CardType::Creature))
        .map(|id| (id, Target::Object(victim), fight::damage_equal_to_power(&*g, id)))
        .collect();
    g.damage_together(&hits);
    Ok(())
}

/// "Choose one. If you control a commander as you cast this spell, you may choose both instead." (CR 601.2b, 700.2): the modes are
/// carried out in the order printed (CR 608.2c).
static MODAL: ModalDef = modes(&[
    mode(
        target_lands_become_elementals,
        "Until end of turn, any number of target lands you control become 1/1 Elemental creatures with vigilance, indestructible, and haste. They're still lands.",
    )
    .targets(&[targets::LAND_YOU_CONTROL.between(0, TargetSpec::ANY_NUMBER)]),
    mode(each_creature_you_control_bites, "Choose target creature you don't control. Each creature you control deals damage equal to its power to that creature.")
        .targets(&[targets::CREATURE_YOU_DONT_CONTROL]),
])
.up_to_if(commander::you_control_a_commander, 2);

pub static CARD: CardDef = CardDef { spell: Some(SpellDef::MODAL), modal: Some(&MODAL), ..oracle::KAMAHLS_WILL };
