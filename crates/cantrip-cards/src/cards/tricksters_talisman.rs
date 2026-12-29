use cantrip_api::*;
use cantrip_mechanics::attach::{attached_object, equip};
use cantrip_mechanics::statics::{grant_delayed_ability, plus_pt};
use cantrip_mechanics::{copy, effects, triggers};
use cantrip_oracle as oracle;

/// "Whenever this creature deals combat damage to a player" (CR 510.2, 603.2), of the ability a Trickster's Talisman gave the creature
/// (CR 613.1f). "Trickster's Talisman" in its text is the one that gave this instance of it (`Query::ability_giver`), carried as the
/// trigger's subject, as Sunfire Torch carries its own.
fn this_creature_deals_combat_damage_to_a_player(q: &dyn Query, asker: &Asker, event: &Event) -> Option<Fired> {
    triggers::deals_combat_damage_to_player(q, asker.source, event)?;
    Fired::about(Target::Object(q.ability_giver(asker)?))
}

/// "You may sacrifice Trickster's Talisman. If you do, create a token that's a copy of this creature." (CR 701.21a, 118.12, 707.2):
/// offered only while the creature's controller can sacrifice the Talisman (CR 608.2d, 101.2). The copy, of the creature as it last was
/// if it has left (CR 608.2h), has neither the Talisman's bonus nor its ability, which are no copiable values.
fn may_sacrifice_the_talisman_for_a_copy(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let Some(talisman) = item.subject.object().filter(|&talisman| g.can_sacrifice(you, talisman)) else { return Ok(()) };
    if effects::ask_may(g, you, item.object, Purpose::Sacrifice)? && !g.sacrifice(you, &[talisman]).is_empty() {
        copy::create_token_copy_of_it(g, item, |_, values| values)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[equip(mana("{2}"), "Equip {2}")],
    delayed: &[triggered(
        when_asked(EventMask::DAMAGE, this_creature_deals_combat_damage_to_a_player),
        may_sacrifice_the_talisman_for_a_copy,
        "Whenever this creature deals combat damage to a player, you may sacrifice Trickster's Talisman. If you do, create a token that's a copy of this creature.",
    )],
    statics: &[
        static_ability(Layer::PtModify, attached_object, plus_pt::<1, 1>, "Invoke Duplicity \u{2014} Equipped creature gets +1/+1."),
        static_ability(
            Layer::Ability,
            attached_object,
            grant_delayed_ability,
            "Equipped creature has \"Whenever this creature deals combat damage to a player, you may sacrifice Trickster's Talisman. If you do, create a token that's a copy of this creature.\"",
        ),
    ],
    ..oracle::TRICKSTERS_TALISMAN
};
