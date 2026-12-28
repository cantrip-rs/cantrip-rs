use cantrip_api::*;
use cantrip_mechanics::attach::{attached_object, equip};
use cantrip_mechanics::statics::plus_pt;
use cantrip_mechanics::targets;
use cantrip_mechanics::triggers::{ATTACHED_CREATURE_DIES_ABOUT_IT, THIS_DIES};
use cantrip_oracle as oracle;

/// "Return that card to the battlefield under your control if it's a Samurai card." (CR 400.7e, 110.2a, 608.2c): the card the
/// creature became, still in the graveyard it went to, its type asked there (the ruling of 2004-12-01: not what the creature
/// was), "Samurai" read through the words of the Equipment's text (CR 612.2). A token has ceased to exist.
fn return_that_samurai_card(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Object(creature) = item.subject else { return Ok(()) };
    let samurai = g.words(item.object).subtype(Subtype::Samurai);
    let cards: Vec<(ObjectId, PlayerId)> = g
        .found_all_after_move(creature)
        .into_iter()
        .filter(|&card| g.chars(card).has_subtype(samurai))
        .map(|card| (card, item.controller))
        .collect();
    g.put_all_onto_battlefield(&cards)?;
    Ok(())
}

/// "Exile equipped creature." (CR 608.2h, 603.10a): the creature Oathkeeper was attached to as it left the battlefield, if it
/// is still there.
fn exile_equipped_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(creature) = g.last_attached_to(item.object).filter(|&c| targets::permanent(g, c)) {
        g.exile(creature);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            ATTACHED_CREATURE_DIES_ABOUT_IT,
            return_that_samurai_card,
            "Whenever equipped creature dies, return that card to the battlefield under your control if it's a Samurai card.",
        ),
        triggered(THIS_DIES, exile_equipped_creature, "When Oathkeeper is put into a graveyard from the battlefield, exile equipped creature."),
        equip(mana("{2}"), "Equip {2}"),
    ],
    statics: &[static_ability(Layer::PtModify, attached_object, plus_pt::<3, 1>, "Equipped creature gets +3/+1.")],
    ..oracle::OATHKEEPER_TAKENOS_DAISHO
};
