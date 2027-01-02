use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "You may play lands from among cards exiled with this enchantment. You may cast spells from among cards exiled with this
/// enchantment. You can't cast more than one spell this way each turn." (CR 607.2a): its controller, any card exiled with this
/// object. The limit is on spells cast by this permission, so a land may be played in a turn a spell is cast (the rulings),
/// and a second Trove has a permission of its own.
fn allows(q: &dyn Query, asker: &Asker, card: ObjectId, player: PlayerId) -> bool {
    let cast_this_way = || q.history().casts_by(player).any(|cast| cast.granted_by().is_some_and(|grant| grant.object == asker.source));
    player == asker.controller && q.exiled_with(q.linked_to(asker)).contains(&card) && (q.chars(card).is(CardType::Land) || !cast_this_way())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        effects::exile_first_target_players_graveyard,
        "When this enchantment enters, exile target opponent's graveyard.",
    )
    .targets(&[targets::OPPONENT])],
    exile_casts: &[ExileCast {
        text: "You may cast spells from among cards exiled with this enchantment.",
        from: ZoneKind::Exile,
        allows,
        additional: Cost::NONE,
        any_type: false,
        any_color: false,
        snow_as_any_color: false,
        lands: true,
        life_for_mana_value: false,
        instead: None,
        spell_replacement: None,
    }],
    ..oracle::HEDONISTS_TROVE
};
