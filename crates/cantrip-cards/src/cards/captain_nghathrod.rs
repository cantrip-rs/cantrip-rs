use cantrip_api::*;
use cantrip_mechanics::{effects, history, lands, statics, targets, triggers};
use cantrip_oracle as oracle;

/// "That player mills that many cards" (CR 510.2, 701.17a): as many as the combat damage the Horror dealt them.
fn that_player_mills_the_damage(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(player) = item.subject.player() {
        g.mill(player, item.matched_damage_amount());
    }
    Ok(())
}

/// "Target artifact or creature card in an opponent's graveyard that was put there from their library this turn" (CR 115.1, 400.7).
fn artifact_or_creature_card_from_their_library(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::card_in_an_opponents_graveyard(q, asker, t)
        && matches!(t, Target::Object(id) if {
            let chars = q.chars(id);
            (chars.is(CardType::Artifact) || chars.is(CardType::Creature))
                && history::put_into_graveyard_from_library_this_turn(q, q.obj(id).owner).contains(&id)
        })
}

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::Ability,
        statics::your_of_subtype::<{ lands::sub(Subtype::Horror) }>,
        statics::have_menace,
        "Horrors you control have menace.",
    )],
    abilities: &[
        triggered(
            when_asked(EventMask::DAMAGE, triggers::subtype_you_control_deal_combat_damage_to_player::<{ lands::sub(Subtype::Horror) }>),
            that_player_mills_the_damage,
            "Whenever a Horror you control deals combat damage to a player, that player mills that many cards.",
        )
        .damage_amount(),
        triggered(
            triggers::YOUR_END_STEP,
            effects::return_first_target_to_battlefield,
            "At the beginning of your end step, choose target artifact or creature card in an opponent's graveyard that was put there from their library this turn. Put it onto the battlefield under your control.",
        )
        .targets(&[target(artifact_or_creature_card_from_their_library)]),
    ],
    ..oracle::CAPTAIN_NGHATHROD
};
