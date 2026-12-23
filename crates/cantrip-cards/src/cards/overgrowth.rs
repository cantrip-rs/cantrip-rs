use cantrip_api::*;
use cantrip_mechanics::mana::enchanted_permanent_tapped_for_mana;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// "... its controller adds an additional {G}{G}" (CR 605.1b, 605.4a): the enchanted land's controller adds two green mana at once.
fn adds_two_green(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Target::Object(land) = item.subject {
        g.add_mana(g.controller(land), Mana::G, 2);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    enchant: Some(targets::LAND),
    abilities: &[triggered(
        when(EventMask::TAPPED, enchanted_permanent_tapped_for_mana),
        adds_two_green,
        "Whenever enchanted land is tapped for mana, its controller adds an additional {G}{G}.",
    )
    .mana_ability(TriggeredMana::Several(Mana::G, 2))],
    ..oracle::OVERGROWTH
};
