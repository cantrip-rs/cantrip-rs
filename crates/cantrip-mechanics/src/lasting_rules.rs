//! Sets for the rules a resolving spell or ability makes (`LastingRule`, CR 611.2c).

use cantrip_api::*;

/// "Creatures" with no other word (CR 611.2c), asked as the rule is read: every creature, whoever controls it, and one that enters
/// after the rule began too (Veiling Oddity's ruling). Veiling Oddity and Venser, the Sojourner ("creatures can't be blocked this
/// turn"), Chaos, Demoralize and Aragorn, King of Gondor ("creatures can't block this turn"), Festival, Goblin Diplomats, Maximum
/// Carnage, Chronomantic Escape, Summon: Yojimbo and Blinding Beam print it.
pub fn every_creature(q: &dyn Query, _: &Asker, _: Target, id: ObjectId) -> bool {
    q.chars(id).is(CardType::Creature)
}

/// "Creatures without flying" (CR 611.2c), asked as the rule is read: a creature that loses flying or enters after the rule began
/// is one too (Seismic Elemental's ruling, 2015-06-22), and one that gains flying is one no more. Falter, Magmatic Chasm, Seismic
/// Stomp and Seismic Elemental print it.
pub fn creatures_without_flying(q: &dyn Query, _: &Asker, _: Target, id: ObjectId) -> bool {
    q.chars(id).is(CardType::Creature) && !q.chars(id).keywords.has(Keyword::Flying)
}

/// The card's first `lasting_rules` entry, about no one object or player, until the turn ends (CR 514.2, 611.2a): the whole
/// effect of "creatures without flying can't block this turn", "creatures can't be blocked this turn" and the like, where the
/// entry's own set says which creatures. Falter, Chaos, Veiling Oddity, Goblin Diplomats, Seismic Elemental, Ruthless Invasion, Awe
/// for the Guilds, Dread Charge and Demoralize print one.
pub fn lasting_rule_this_turn(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.add_lasting_rule(item, 0, Target::None, Duration::EndOfTurn);
    Ok(())
}

/// The one object the rule's words named as it began (`about`, `Game::add_lasting_rule`): "that creature", "that token". A
/// permanent that leaves and returns is a new object the rule never names (CR 400.7). Whippoorwill's "damage that would be
/// dealt to that creature this turn can't be prevented or dealt instead to another permanent or player", Howlsquad Heavy's
/// "that token attacks this combat if able", and Nettling Imp's, Norritt's and Arcum's Whistle's "that creature attacks this
/// turn if able" (`combat::MUST_ATTACK_THIS_TURN`), and Illusionist's Gambit's "each of those creatures attacks that combat if able".
pub fn the_object_named(_: &dyn Query, _: &Asker, about: Target, id: ObjectId) -> bool {
    about == Target::Object(id)
}

/// "Creatures [that player] controls" (CR 611.2c), asked as the rule is read: whoever controls them now, so a creature that
/// comes under the named player's control later in the turn is taken in and one that leaves it is let go. For a rule of the game,
/// which changes no characteristics or control. Headliner Scarlett ("can't block"), Instigator
/// ("attack if able"), Imaginary Threats (that and "don't untap"), Oriss, Samite Guardian and Peace in Our Time ("can't attack") print it.
pub fn creatures_that_player_controls(q: &dyn Query, _: &Asker, about: Target, id: ObjectId) -> bool {
    q.chars(id).is(CardType::Creature) && about.player() == Some(q.controller(id))
}

/// "Creatures you control" as the set of a lasting rule (CR 611.2c): whatever is a creature under the control of the rule's
/// controller each time the rule is read, one that entered or became a creature after it was made included. Joraga Invocation
/// ("must be blocked"), Keeper of Keys and Jace, Arcane Strategist ("can't be blocked") print it.
pub fn creatures_you_control(q: &dyn Query, asker: &Asker, _: Target, id: ObjectId) -> bool {
    q.chars(id).is(CardType::Creature) && q.controller(id) == asker.controller
}

/// The creature spells `player` has cast this turn (CR 601.2i), with their types as each was cast, in the order cast. A copy
/// isn't cast (CR 707.10); a cast from any zone counts.
pub fn creature_spells_cast_this_turn(q: &dyn Query, player: PlayerId) -> Vec<ObjectId> {
    let history = q.history();
    history.casts_by(player).filter(|cast| cast.chars(q).is(CardType::Creature)).map(|cast| cast.spell).collect()
}

/// "The next creature spell you cast this turn" (CR 611.2c) as the set of a lasting rule, and for a replacement effect to ask of a
/// spell: the value of either is the number of creature spells its controller had cast this turn as it was made
/// (`creature_spells_cast_this_turn`). Insist ("can't be countered") and Savage Summoning (that, and "enters with an additional
/// +1/+1 counter on it") print it.
pub fn the_next_creature_spell_you_cast(q: &dyn Query, asker: &Asker, _: Target, id: ObjectId) -> bool {
    creature_spells_cast_this_turn(q, asker.controller).get(q.replacement_value() as usize) == Some(&id)
}

/// The card's first `lasting_rules` entry about the first target, a player, until the turn ends (CR 611.2a). Nothing if the target
/// is no longer legal (CR 608.2b). Instigator ("creatures target player controls attack this turn if able") and Pardic Miner
/// ("target player can't play lands this turn") print it.
pub fn about_target_player_this_turn(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(player) = crate::targets::player(g, item, 0) {
        g.add_lasting_rule(item, 0, Target::Player(player), Duration::EndOfTurn);
    }
    Ok(())
}

/// The rules about creatures `player` chose and those they didn't, as one instruction (CR 611.2c): the rule of number `rules[0]` of the
/// card's `lasting_rules` about the player, then the one of number `rules[1]` about each creature chosen, in that order, which is what
/// `choices_made_by` reads them back by. None chosen is a choice too. Oracle en-Vec, Fight or Flight ("only creatures in the pile
/// of their choice") and Last Night Together ("only the chosen creatures", its targets) make them.
pub fn about_a_choice(g: &mut dyn Game, item: &StackItem, player: PlayerId, chosen: &[ObjectId], rules: [u8; 2], duration: Duration) {
    instruction(g, |g| {
        g.add_lasting_rule(item, rules[0], Target::Player(player), duration);
        for &creature in chosen {
            g.add_lasting_rule(item, rules[1], Target::Object(creature), duration);
        }
    });
}

/// The choices `source`'s ability, as `card`'s, made that still last (`about_a_choice`): each the player who chose and the creatures
/// they chose. A creature belongs to the last player named before it. Oracle en-Vec, Fight or Flight and Last Night Together read them.
pub fn choices_made_by(q: &dyn Query, source: ObjectId, card: &'static CardDef) -> Vec<(PlayerId, Vec<ObjectId>)> {
    let card = q.card_id(card);
    let mut choices: Vec<(PlayerId, Vec<ObjectId>)> = Vec::new();
    for effect in q.state().effects.iter().filter(|e| e.source == source) {
        match effect.kind {
            EffectKind::LastingRule { card: c, about: Target::Player(player), .. } if c == card => choices.push((player, Vec::new())),
            EffectKind::LastingRule { card: c, about: Target::Object(creature), .. } if c == card => {
                if let Some((_, chosen)) = choices.last_mut() {
                    chosen.push(creature);
                }
            }
            _ => {}
        }
    }
    choices
}

/// "Other creatures can't attack" (CR 508.1c, 611.2c), as the set of the rule about the player who chose: every creature some choice of
/// that player's leaves out, one that arrives later included, during that player's turn. Two choices leave only the creatures in both.
/// Oracle en-Vec and Fight or Flight ("only creatures in the pile of their choice can attack") print it.
pub fn not_chosen_on_their_turn(q: &dyn Query, asker: &Asker, card: &'static CardDef, about: Target, id: ObjectId) -> bool {
    let active = q.state().turn.active;
    about == Target::Player(active)
        && choices_made_by(q, asker.source, card).iter().any(|(player, chosen)| *player == active && !chosen.contains(&id))
}

/// "Noncreature spells" (CR 112.1, 205.2) as the set of a `LastingRuleKind::CantBeCast`: judged of the spell as it would be cast, so
/// a face-down spell, a creature spell (CR 708.4), is none. Hope of Ghirapur and Ranger-Captain of Eos print it.
pub fn noncreature_spells(q: &dyn Query, _: &Asker, _: Target, id: ObjectId) -> bool {
    !q.chars(id).is(CardType::Creature)
}

/// "You may cast spells from your hand [this turn] without paying their mana costs" as the `cost` of a `GrantedWay` (CR 118.9): nothing
/// for any spell; a land is played, not cast (CR 305.1), so it has none. Yusri, Fortune's Flame and Chandra, Flame's Catalyst print it.
pub fn nothing_for_a_spell(q: &dyn Query, _: &Asker, card: ObjectId, _: PlayerId) -> Option<Cost> {
    (!q.chars(card).is(CardType::Land)).then_some(Cost::NONE)
}

/// "Each opponent can't cast [spells] during that player's next turn" (CR 101.2, 611.2a): the card's first `lasting_rules` entry, one
/// rule for each opponent, about that player's own next turn. One made during an opponent's turn is about the turn they take
/// after it, so the rule carries the number of the turn it was made in. Azor, the Lawbringer and Sphinx's Decree print it, the
/// entry's set being `instants_and_sorceries_in_their_next_turn`.
pub fn about_each_opponents_next_turn(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let opponents: Vec<PlayerId> = g.state().opponents(item.controller).collect();
    let made = g.state().turn.number;
    instruction(g, |g| {
        for player in opponents {
            g.add_lasting_rule_with_value(item, 0, Target::Player(player), made, Duration::EndOfNextTurnOf(player));
        }
    });
    Ok(())
}

/// Instant and sorcery spells, during a turn of the player named that began after the rule was made
/// (`about_each_opponents_next_turn`); the engine binds that player alone (`LastingRuleKind::CantBeCast`).
pub fn instants_and_sorceries_in_their_next_turn(q: &dyn Query, _: &Asker, about: Target, spell: ObjectId) -> bool {
    let turn = &q.state().turn;
    about == Target::Player(turn.active) && turn.number != q.replacement_value() && crate::library::instant_or_sorcery_card(q, spell)
}
