use cantrip_api::*;
use cantrip_mechanics::attach::{attach_to_target, equip};
use cantrip_mechanics::triggers::{ATTACHED_CREATURE_ATTACKS_SUBJECT, THIS_ENTERS};
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Tap target creature defending player controls and put a stun counter on it. Then Mjölnir deals damage to each opponent
/// equal to the number of tapped creatures that opponent controls." (CR 508.5, 701.26a, 122.1d, 120.2, 608.2b): with the one
/// target illegal the ability doesn't resolve, so no damage is dealt either (ruling). The counter goes on a creature already
/// tapped too. The tapped creatures are counted after it, per opponent of the ability's controller, and all the damage is
/// dealt at once.
fn tap_stun_and_strike(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::tap_and_stun::<1>(g, item)?;
    g.end_sentence();
    let hits: Vec<(ObjectId, Target, u32)> = g
        .state()
        .opponents(item.controller)
        .map(|opponent| {
            let tapped = g.permanents_of(opponent).into_iter().filter(|&id| g.obj(id).tapped && g.chars(id).is(CardType::Creature)).count();
            (item.object, Target::Player(opponent), tapped as u32)
        })
        .filter(|&(_, _, n)| n > 0)
        .collect();
    g.damage_together(&hits);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        // "When Mjölnir enters, attach it to target legendary creature you control." Not an equip ability.
        triggered(THIS_ENTERS, attach_to_target, "When Mj\u{f6}lnir enters, attach it to target legendary creature you control.")
            .targets(&[targets::LEGENDARY_CREATURE_YOU_CONTROL]),
        triggered(
            ATTACHED_CREATURE_ATTACKS_SUBJECT,
            tap_stun_and_strike,
            "Whenever equipped creature attacks, tap target creature defending player controls and put a stun counter on it. Then Mj\u{f6}lnir deals damage to each opponent equal to the number of tapped creatures that opponent controls.",
        )
        .targets(&[targets::CREATURE_DEFENDING_PLAYER_CONTROLS]),
        equip(mana("{4}"), "Equip {4}"),
    ],
    ..oracle::MJ_LNIR_STORM_HAMMER
};
