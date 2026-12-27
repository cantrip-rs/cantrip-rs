use cantrip_api::*;
use cantrip_mechanics::attach::{attached_object, equip, may_attach_to_it};
use cantrip_mechanics::statics::has_delayed_ability;
use cantrip_mechanics::triggers::{creature_of_subtype_enters, YOU_DRAW_A_CARD};
use cantrip_mechanics::{effects, lands};
use cantrip_oracle as oracle;

/// "Equipped creature has [a triggered ability] and [an activated ability]" (CR 613.1f): one effect gives both, the card's two
/// `delayed` entries in the order printed. They are the creature's own, so its controller draws and it is the one that grows.
fn have_both_abilities(q: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    has_delayed_ability::<0>(q, source, chars);
    has_delayed_ability::<1>(q, source, chars);
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::ZONE_CHANGE, creature_of_subtype_enters::<{ lands::sub(Subtype::Wizard) }>),
            may_attach_to_it,
            "Whenever a Wizard creature enters, you may attach this Equipment to it.",
        ),
        equip(mana("{3}"), "Equip {3}"),
    ],
    delayed: &[
        triggered(
            YOU_DRAW_A_CARD,
            effects::this_gets_and_gains_flying::<1, 1>,
            "Whenever you draw a card, this creature gets +1/+1 and gains flying until end of turn.",
        ),
        ability(cost("{4}"), effects::draw_a_card, "{4}: Draw a card."),
    ],
    statics: &[static_ability(
        Layer::Ability,
        attached_object,
        have_both_abilities,
        "Equipped creature has \"Whenever you draw a card, this creature gets +1/+1 and gains flying until end of turn\" and \"{4}: Draw a card.\"",
    )],
    ..oracle::DIVINERS_WAND
};
