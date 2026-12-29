use cantrip_api::*;
use cantrip_mechanics::{effects, same_name, statics};
use cantrip_oracle as oracle;

/// "Whenever an opponent casts a creature or planeswalker spell with the same name as a card in their graveyard" (CR 601.2i,
/// 201.2a): the graveyard as the spell has been cast, so a card exiled to pay for it, and the spell itself cast from there, are
/// not in it (the rulings). The caster is the subject.
fn opponent_casts_a_namesake(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let Event::SpellCast { spell, player, .. } = *event else { return None };
    let chars = q.chars(spell);
    if !q.state().opponents(me.controller).any(|p| p == player)
        || !(chars.is(CardType::Creature) || chars.is(CardType::Planeswalker))
        || !q.state().graveyard_cards(player).any(|card| same_name(q, card, spell))
    {
        return None;
    }
    Fired::about(Target::Player(player))
}

pub static CARD: CardDef = CardDef {
    // "Other creatures you control have haste." (CR 702.10, 613.1f)
    statics: &[static_ability(Layer::Ability, statics::other_creatures_you_control, statics::have_haste, "Other creatures you control have haste.")],
    abilities: &[triggered(
        when_asked(EventMask::SPELL_CAST, opponent_casts_a_namesake),
        effects::that_player_loses_life::<10>,
        "Whenever an opponent casts a creature or planeswalker spell with the same name as a card in their graveyard, that player loses 10 life.",
    )],
    ..oracle::DRAGONLORD_KOLAGHAN
};
