use cantrip_api::*;
use cantrip_mechanics::attach::equip;
use cantrip_mechanics::library::{self, Rest};
use cantrip_mechanics::statics::{grant_delayed_ability, has_delayed_ability, your_of_subtype};
use cantrip_mechanics::{crew, lands, select, triggers};
use cantrip_oracle as oracle;

/// "An Equipment or Vehicle card" (CR 205.3g), the types read through the words of this card's text (CR 612.2).
const EQUIPMENT_OR_VEHICLE_CARD: Selection = Selection::of(
    select::up_to(1),
    &[select::subtype_card_of_either::<{ lands::sub(Subtype::Equipment) }, { lands::sub(Subtype::Vehicle) }>()],
)
.called("Equipment or Vehicle");

/// "Look at the top seven cards of your library. You may reveal an Equipment or Vehicle card from among them and put it into
/// your hand. Put the rest on the bottom of your library in a random order." (CR 701.20a, 401.4)
fn look_at_seven(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::look_at_top_select(g, item.controller, item.object, 7, EQUIPMENT_OR_VEHICLE_CARD, true, Rest::BottomRandom)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        look_at_seven,
        "When Astor enters, look at the top seven cards of your library. You may reveal an Equipment or Vehicle card from among them and put it into your hand. Put the rest on the bottom of your library in a random order.",
    )],
    // The two abilities it gives (CR 702.6a, 702.122a), each beside whatever the permanent has already.
    delayed: &[equip(mana("{1}"), "Equip {1}"), crew::crew(1, "Crew 1")],
    statics: &[
        static_ability(Layer::Ability, your_of_subtype::<{ lands::sub(Subtype::Equipment) }>, grant_delayed_ability, "Equipment you control have equip {1}."),
        static_ability(Layer::Ability, your_of_subtype::<{ lands::sub(Subtype::Vehicle) }>, has_delayed_ability::<1>, "Vehicles you control have crew 1."),
    ],
    ..oracle::ASTOR_BEARER_OF_BLADES
};
