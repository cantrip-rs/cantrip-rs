use cantrip_api::*;
use cantrip_mechanics::amass::amass_orcs;
use cantrip_mechanics::triggers::{an_opponent_casts_a_spell, subtype_you_control_deal_combat_damage_to_player, ward_sacrifice_a_legendary_artifact_or_legendary_creature};
use cantrip_mechanics::{effects, lands, the_ring, tokens};
use cantrip_oracle as oracle;

const ASK: Question = Question::new("Discard", "discard your hand?", "If you do, draw four cards", "Discard, draw four", "Keep your hand");

/// "You may discard your hand. If you do, draw four cards." (CR 608.2c-d, 701.9, 121.1): its controller is asked as the ability
/// resolves; an empty hand may be discarded too and counts as having done it.
fn may_discard_hand_to_draw_four(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if effects::may_discard_hand(g, item, &ASK)?.is_some() {
        g.draw(item.controller, 4);
    }
    Ok(())
}

pub static EXTRA: &[&CardDef] = &[&tokens::ORC_ARMY];

pub static CARD: CardDef = CardDef {
    abilities: &[
        ward_sacrifice_a_legendary_artifact_or_legendary_creature("Ward\u{2014}Sacrifice a legendary artifact or legendary creature."),
        triggered(when_asked(EventMask::SPELL_CAST, an_opponent_casts_a_spell), amass_orcs::<1>, "Whenever an opponent casts a spell, amass Orcs 1."),
        // One trigger for each Army and each player it dealt combat damage to (CR 510.2, 603.2): "an Army", not "one or more".
        triggered(
            when_asked(EventMask::DAMAGE, subtype_you_control_deal_combat_damage_to_player::<{ lands::sub(Subtype::Army) }>),
            the_ring::the_ring_tempts_you,
            "Whenever an Army you control deals combat damage to a player, the Ring tempts you.",
        ),
        triggered(the_ring::RING_TEMPTS_YOU, may_discard_hand_to_draw_four, "Whenever the Ring tempts you, you may discard your hand. If you do, draw four cards."),
    ],
    ..oracle::SAURON_THE_DARK_LORD
};
