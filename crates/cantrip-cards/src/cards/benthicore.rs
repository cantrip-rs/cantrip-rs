use cantrip_api::*;
use cantrip_mechanics::{effects, lands, tokens, triggers, untapped_subtype_you_control};
use cantrip_oracle as oracle;

/// "Untap this creature. It gains shroud until end of turn." (CR 701.26b, 611.2a, 702.18a): the two instructions are one
/// ability's effect, both about this creature.
fn untap_and_gain_shroud(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::untap_self(g, item)?;
    effects::this_gains_until_end_of_turn(g, item, Keyword::Shroud)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            tokens::create_two_merfolk_wizards,
            "When this creature enters, create two 1/1 blue Merfolk Wizard creature tokens.",
        ),
        ability(
            tap_untapped(2, untapped_subtype_you_control::<{ lands::sub(Subtype::Merfolk) }>),
            untap_and_gain_shroud,
            "Tap two untapped Merfolk you control: Untap this creature. It gains shroud until end of turn. (It can't be the target of spells or abilities.)",
        ),
    ],
    ..oracle::BENTHICORE
};

pub static EXTRA: &[&CardDef] = &[&tokens::MERFOLK_WIZARD];
