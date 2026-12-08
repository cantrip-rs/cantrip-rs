use cantrip_api::*;
use cantrip_mechanics::ninjutsu;
use cantrip_mechanics::tokens;
use cantrip_mechanics::triggers::creature_you_control_deals_combat_damage_to_player;
use cantrip_oracle as oracle;

/// "Whenever one or more Ninja or Rogue creatures you control deal combat damage to a player" (CR 510.2, 603.2c): a
/// creature you control that is a Ninja or a Rogue as it dealt the damage, each word read through this card's own text
/// (CR 612.2); the player damaged is the trigger's subject, and `sums_per_subject` makes one trigger for each player the
/// batch damaged.
fn ninja_or_rogue_you_control_deal_combat_damage_to_player(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let Event::Damage { source, .. } = event else { return None };
    let words = q.words(me.source);
    let chars = q.chars(*source);
    if chars.has_subtype(words.subtype(Subtype::Ninja)) || chars.has_subtype(words.subtype(Subtype::Rogue)) {
        creature_you_control_deals_combat_damage_to_player(q, me, event)
    } else {
        None
    }
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ninjutsu::ninjutsu(mana("{1}{U}"), "Ninjutsu {1}{U} ({1}{U}, Return an unblocked attacker you control to hand: Put this card onto the battlefield from your hand tapped and attacking.)"),
        triggered(
            when_asked(EventMask::DAMAGE, ninja_or_rogue_you_control_deal_combat_damage_to_player),
            tokens::create_a_treasure,
            "Whenever one or more Ninja or Rogue creatures you control deal combat damage to a player, create a Treasure token.",
        )
        .sums_per_subject(),
    ],
    ..oracle::PROSPEROUS_THIEF
};

pub static EXTRA: &[&CardDef] = &[&tokens::TREASURE];
