use cantrip_api::*;
use cantrip_mechanics::{effects, lands, tokens, triggers};
use cantrip_oracle as oracle;

/// "You may play Forests from your graveyard." (CR 305.1, 205.3i): a land card with the land type as this card's words name it
/// (CR 612.2), basic or not; each still uses a land play of the turn (CR 305.2).
fn a_forest(q: &dyn Query, asker: &Asker, card: ObjectId, player: PlayerId) -> Option<Cost> {
    let c = q.chars(card);
    let forest = q.words(asker.source).subtype(Subtype::Forest);
    (player == asker.controller && c.is(CardType::Land) && c.has_subtype(forest)).then_some(Cost::NONE)
}

fn create_elemental(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::ELEMENTAL_5_3_GREEN, 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    granted_ways: &[GrantedWay { text: "You may play Forests from your graveyard.", cost: a_forest, lands: true, permission: true, ..GrantedWay::CAST }],
    abilities: &[
        triggered(
            when_asked(EventMask::ZONE_CHANGE, triggers::of_subtype_you_control_enters::<{ lands::sub(Subtype::Forest) }>),
            create_elemental,
            "Whenever a Forest you control enters, create a 5/3 green Elemental creature token.",
        ),
        triggered(
            when_asked(EventMask::ZONE_CHANGE, triggers::of_subtype_you_control_dies::<{ lands::sub(Subtype::Elemental) }>),
            |g, item| effects::may_mill(g, item, 3),
            "Whenever an Elemental you control dies, you may mill three cards.",
        ),
    ],
    ..oracle::TITANIA_NATURES_FORCE
};

pub static EXTRA: &[&CardDef] = &[&tokens::ELEMENTAL_5_3_GREEN];
