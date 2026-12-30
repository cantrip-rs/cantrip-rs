use cantrip_api::*;
use cantrip_mechanics::{lands, tokens, triggers};
use cantrip_oracle as oracle;

/// A Desert land card, which Hazezon's controller may play from their graveyard (CR 305.1): the word "Desert" is read through
/// Hazezon's text (CR 612.2), and the card as it is in the graveyard.
fn desert_land(q: &dyn Query, asker: &Asker, card: ObjectId, player: PlayerId) -> Option<Cost> {
    let chars = q.chars(card);
    (player == asker.controller && chars.is(CardType::Land) && chars.has_subtype(q.words(asker.source).subtype(Subtype::Desert))).then_some(Cost::NONE)
}

/// "Create two 1/1 red, green, and white Sand Warrior creature tokens" (CR 111.1), together.
fn create_two_sand_warriors(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::SAND_WARRIOR, 2)?;
    Ok(())
}

/// Desertwalk is in the Oracle text (CR 702.14). "You may play Desert lands from your graveyard" (CR 305.1, 305.2): a permission, so the
/// land still uses the land play of the turn.
pub static CARD: CardDef = CardDef {
    granted_ways: &[GrantedWay {
        text: "You may play Desert lands from your graveyard.",
        cost: desert_land,
        lands: true,
        permission: true,
        ..GrantedWay::CAST
    }],
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, triggers::of_subtype_you_control_enters::<{ lands::sub(Subtype::Desert) }>),
        create_two_sand_warriors,
        "Whenever a Desert you control enters, create two 1/1 red, green, and white Sand Warrior creature tokens.",
    )],
    ..oracle::HAZEZON_SHAPER_OF_SAND
};

pub static EXTRA: &[&CardDef] = &[&tokens::SAND_WARRIOR];
