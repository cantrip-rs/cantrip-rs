use cantrip_api::*;
use cantrip_mechanics::attach::{attached_object, equip};
use cantrip_mechanics::statics::{grant_delayed_ability, have_vigilance, plus_pt};
use cantrip_mechanics::triggers::{ATTACHED_CREATURE_DIES, YOUR_UPKEEP};
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Target opponent gains control of this Equipment." (CR 608.2b, 611.2a): nothing to do if the opponent is no longer a legal
/// target; an Equipment that has left the battlefield is not the object it was (CR 400.7) and nothing gains control of it.
fn opponent_gains_control_of_this(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(opponent) = targets::player(g, item, 0) else { return Ok(()) };
    g.gain_control(item.object, item.object, opponent, Duration::Indefinite);
    Ok(())
}

/// "Vigilance and \"At the beginning of your upkeep, draw a card.\"" (CR 613.1f): both are the equipped creature's abilities.
fn have_vigilance_and_the_draw(view: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    have_vigilance(view, source, chars);
    grant_delayed_ability(view, source, chars);
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(ATTACHED_CREATURE_DIES, opponent_gains_control_of_this, "Whenever equipped creature dies, target opponent gains control of this Equipment.")
            .targets(&[targets::OPPONENT]),
        equip(mana("{2}"), "Equip {2}"),
    ],
    delayed: &[triggered(YOUR_UPKEEP, effects::draw_a_card, "At the beginning of your upkeep, draw a card.")],
    statics: &[
        static_ability(Layer::Ability, attached_object, have_vigilance_and_the_draw, "Equipped creature has vigilance and \"At the beginning of your upkeep, draw a card.\""),
        static_ability(Layer::PtModify, attached_object, plus_pt::<2, 0>, "Equipped creature gets +2/+0.").continues(),
    ],
    ..oracle::AVARICE_AMULET
};
