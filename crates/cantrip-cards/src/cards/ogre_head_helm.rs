use cantrip_api::*;
use cantrip_mechanics::attach::attached_object;
use cantrip_mechanics::effects::{ask_may, discard_hand_then_draw};
use cantrip_mechanics::reconfigure;
use cantrip_mechanics::statics::plus_pt;
use cantrip_mechanics::triggers::THIS_OR_EQUIPPED_CREATURE_DEALS_COMBAT_DAMAGE_TO_PLAYER;
use cantrip_oracle as oracle;

const ASK: Question = Question::new("SacrificeForNewHand", "sacrifice the creature that dealt the damage?", "If you do, discard your hand, then draw three cards", "Sacrifice", "Don't");

/// "You may sacrifice it. If you do, discard your hand, then draw three cards" (CR 608.2d, 701.21a, 701.9): "it" is the
/// creature that dealt the damage, the trigger's subject - the equipped creature, not the Helm attached to it. Nothing is
/// asked when you can't sacrifice that creature: it has left the battlefield, or another player controls it.
fn may_sacrifice_it_to_discard_and_draw(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Object(it) = item.subject else { return Ok(()) };
    let you = item.controller;
    if g.can_sacrifice(you, it) && ask_may(g, you, item.object, Purpose::Ask(&ASK))? && !g.sacrifice(you, &[it]).is_empty() {
        g.end_sentence();
        discard_hand_then_draw(g, item, 3)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            THIS_OR_EQUIPPED_CREATURE_DEALS_COMBAT_DAMAGE_TO_PLAYER,
            may_sacrifice_it_to_discard_and_draw,
            "Whenever this creature or equipped creature deals combat damage to a player, you may sacrifice it. If you do, discard your hand, then draw three cards.",
        ),
        reconfigure::attach(mana("{3}"), "Reconfigure {3} ({3}: Attach this permanent to another target creature you control. Reconfigure only as a sorcery.)"),
        reconfigure::unattach(mana("{3}"), "Reconfigure {3} ({3}: Unattach this permanent. Reconfigure only if it is attached to a creature and only as a sorcery.)"),
    ],
    statics: &[
        static_ability(Layer::PtModify, attached_object, plus_pt::<2, 2>, "Equipped creature gets +2/+2."),
        reconfigure::NOT_A_CREATURE_WHILE_ATTACHED,
    ],
    reconfigure: true,
    ..oracle::OGRE_HEAD_HELM
};
