use cantrip_api::*;
use cantrip_mechanics::{lands, statics, targets, tokens};
use cantrip_oracle as oracle;

/// "Legendary Humans you control" (CR 613.1f, 205.4): permanents with the supertype and the type, as the earlier layers made
/// them.
fn legendary_humans_you_control(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    so_far.supertypes.legendary && statics::your_of_subtype::<{ lands::sub(Subtype::Human) }>(q, source, affected, so_far)
}

/// "Exile target card from a graveyard. If it was a creature card, create a 1/1 white Human Soldier creature token." (CR
/// 608.2c, 608.2h): the card's types are read before it leaves; with the target illegal the ability does nothing (CR 608.2b).
fn exile_card_then_soldier_if_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(card) = targets::object(g, item, 0) else { return Ok(()) };
    let creature = g.chars(card).is(CardType::Creature);
    g.exile(card);
    if creature {
        g.end_sentence();
        tokens::create(g, item.controller, &tokens::HUMAN_SOLDIER, 1)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(Layer::Ability, legendary_humans_you_control, statics::have_indestructible, "Legendary Humans you control have indestructible.")],
    abilities: &[ability(
        cost("{2}{W}{B}"),
        exile_card_then_soldier_if_creature,
        "{2}{W}{B}: Exile target card from a graveyard. If it was a creature card, create a 1/1 white Human Soldier creature token.",
    )
    .targets(&[targets::CARD_IN_A_GRAVEYARD])],
    ..oracle::GENERALS_ENFORCER
};

pub static EXTRA: &[&CardDef] = &[&tokens::HUMAN_SOLDIER];
