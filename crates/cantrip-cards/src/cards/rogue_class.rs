use cantrip_api::*;
use cantrip_mechanics::{class, library, statics, top_of_library, triggers};
use cantrip_oracle as oracle;

/// "Exile the top card of that player's library face down. You may look at it for as long as it remains exiled" (CR 406.3): the
/// player dealt damage is the trigger's subject. The card is exiled with this Class (CR 607.2a), which its level 3 ability reads.
fn exile_their_top_card_face_down(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = item.subject.player() else { return Ok(()) };
    let top = top_of_library(g, player, 1);
    let by = g.linked(item);
    let exiled = g.exile_face_down(&top, Some(by));
    let exiled = library::still_exiled(g, &exiled);
    g.look_at(item.controller, &exiled);
    Ok(())
}

/// "You may play cards exiled with this Class" at level 3 (CR 601.3, 305.1, 607.2a): the cards this very object exiled, at any
/// level, and not those of another Rogue Class.
fn exiled_with_this_class(q: &dyn Query, asker: &Asker, card: ObjectId, player: PlayerId) -> bool {
    player == asker.controller && class::level(q, asker.source) >= 3 && q.exiled_with(q.linked_to(asker)).contains(&card)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::DAMAGE, triggers::creature_you_control_deals_combat_damage_to_player),
            exile_their_top_card_face_down,
            "Whenever a creature you control deals combat damage to a player, exile the top card of that player's library face down. You may look at it for as long as it remains exiled.",
        ),
        class::level_two("{1}{U}{B}", "{1}{U}{B}: Level 2"),
        class::level_three("{2}{U}{B}", "{2}{U}{B}: Level 3"),
    ],
    statics: &[static_ability(Layer::Ability, class::your_creatures_at_level::<2>, statics::have_menace, "Creatures you control have menace.")],
    // "... and you may spend mana as though it were mana of any color to cast those spells" (CR 609.4b): of any color, so a {C}
    // in a cost still needs colorless mana.
    exile_casts: &[ExileCast {
        text: "Play with mana of any color",
        from: ZoneKind::Exile,
        allows: exiled_with_this_class,
        additional: Cost::NONE,
        any_type: false,
        any_color: true,
        snow_as_any_color: false,
        lands: true,
        life_for_mana_value: false,
        instead: None,
        spell_replacement: None,
    }],
    ..oracle::ROGUE_CLASS
};
