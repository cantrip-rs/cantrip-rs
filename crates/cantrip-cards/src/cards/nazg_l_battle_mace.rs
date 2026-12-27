use cantrip_api::*;
use cantrip_mechanics::attach::{attached_object, equip};
use cantrip_mechanics::effects::return_what_it_became_under;
use cantrip_mechanics::statics::{has_delayed_ability, have_deathtouch, have_menace};
use cantrip_mechanics::triggers::{an_opponent_sacrifices_a_nontoken_permanent, annihilator};
use cantrip_oracle as oracle;

const PAY_THREE_LIFE: Question = Question::new(
    "PayThreeLife",
    "pay {cost}?",
    "If you don't, it is put onto the battlefield under the control of the ability's controller",
    "Pay {cost}",
    "Don't pay",
)
.no_default();

/// "... put that card onto the battlefield under your control unless that player pays 3 life" (CR 118.12, 119.4): the opponent who
/// sacrificed the permanent (`data[0]` of the trigger) is asked first. Paying 3 life keeps the card where it is; one who has less
/// than 3 life cannot pay, so the card goes. It is put from
/// whichever public zone it was put into, and only if it hasn't left it (CR 400.7).
fn put_unless_that_player_pays_three_life(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let opponent = PlayerId(item.data[0] as u8);
    if g.may_pay(g.item_asker(item, opponent), item.object, life(3), &PAY_THREE_LIFE)? {
        return Ok(());
    }
    let Some(permanent) = item.subject.object() else { return Ok(()) };
    return_what_it_became_under(g, permanent, item.controller, &[])
}

const STATIC_TEXT: &str = "Equipped creature has menace, deathtouch, annihilator 1, and \"Whenever an opponent sacrifices a nontoken permanent, put that card onto the battlefield under your control unless that player pays 3 life.\"";

/// The equipped creature gains menace, deathtouch, annihilator 1 and the opponent-sacrifice ability (CR 613.1f, 702.86a): the last
/// two are the card's `delayed` abilities 0 and 1, given by `has_delayed_ability`, so they trigger from the creature
/// and its controller controls them.
pub static CARD: CardDef = CardDef {
    abilities: &[equip(mana("{3}"), "Equip {3}")],
    delayed: &[
        annihilator::<1>("Annihilator 1 (Whenever this creature attacks, defending player sacrifices a permanent of their choice.)"),
        triggered(
            when_asked(EventMask::ZONE_CHANGE, an_opponent_sacrifices_a_nontoken_permanent),
            put_unless_that_player_pays_three_life,
            "Whenever an opponent sacrifices a nontoken permanent, put that card onto the battlefield under your control unless that player pays 3 life.",
        ),
    ],
    statics: &[
        static_ability(Layer::Ability, attached_object, have_menace, STATIC_TEXT),
        static_ability(Layer::Ability, attached_object, have_deathtouch, STATIC_TEXT),
        static_ability(Layer::Ability, attached_object, has_delayed_ability::<0>, STATIC_TEXT),
        static_ability(Layer::Ability, attached_object, has_delayed_ability::<1>, STATIC_TEXT),
    ],
    ..oracle::NAZG_L_BATTLE_MACE
};
