use cantrip_api::*;
use cantrip_mechanics::attach::{attached_object, equip};
use cantrip_mechanics::library::{look_at_top, Rest};
use cantrip_mechanics::statics::{self, have_vigilance, plus_pt};
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

/// "Whenever equipped creature attacks, look at the top six cards of your library. You may reveal a card that shares a creature
/// type with that creature from among them and put it into your hand. Put the rest on the bottom of your library in a random
/// order." (CR 508.1m, 701.20a, 401.4): the creature the trigger is about is the one attacking, and it is what the card must share
/// a creature type with (CR 205.3m), read as it is now, or as it last was on the battlefield (the ruling). The cards looked at are all six; the choice is up to one, and a card that
/// shares no type with it is not offered (CR 608.2c).
fn look_at_top_six_for_a_sharing_card(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = item.subject.object() else { return Ok(()) };
    let mine = g.chars(creature).subtypes;
    look_at_top(g, item.controller, item.object, 6, (0, 1), true, |chars: &Chars| statics::shares_creature_type(mine, chars.subtypes), Rest::BottomRandom)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        equip(mana("{1}"), "Equip {1}"),
        triggered(
            when(EventMask::ATTACKS, triggers::attached_creature_attacks_subject),
            look_at_top_six_for_a_sharing_card,
            "Whenever equipped creature attacks, look at the top six cards of your library. You may reveal a card that shares a creature type with that creature from among them and put it into your hand. Put the rest on the bottom of your library in a random order.",
        ),
    ],
    statics: &[
        static_ability(Layer::Ability, attached_object, have_vigilance, "Equipped creature gets +1/+1 and has vigilance."),
        static_ability(Layer::PtModify, attached_object, plus_pt::<1, 1>, "Equipped creature gets +1/+1 and has vigilance.").continues(),
    ],
    ..oracle::CONJURERS_MANTLE
};
