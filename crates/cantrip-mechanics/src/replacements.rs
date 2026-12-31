//! Replacement effects (CR 614) many cards print.

use cantrip_api::*;

fn add_a_finality_counter(_: &dyn Query, _: &Asker, _: ObjectId, proposal: &mut Proposal) {
    if let Proposal::ZoneChange(z) = proposal {
        z.counters[CounterKind::Finality as usize] += 1;
    }
}

/// "That creature enters with a finality counter" (CR 614.1c, 122.6): a replacement effect about a spell, applied as it
/// enters the battlefield from the stack (`next_creature_counter::spell_enters`); Leonardo, Sewer Samurai, Overflow
/// Submatrix and Intrepid Paleontologist.
pub const SPELL_ENTERS_WITH_FINALITY: GrantedReplacementDef = granted_replacement(
    ReplacementKind::ZoneChange,
    crate::next_creature_counter::spell_enters,
    add_a_finality_counter,
    "enters with a finality counter on it",
);

/// "If one or more [counters of this kind] would be put on a [permanent of these types] you control, that many plus one
/// [of that kind] are put on it instead" (CR 122.6, 614.1a): whether it replaces this event. Keyed to the recipient, never
/// to who puts the counters; a permanent entering with counters is judged as it would exist on the battlefield (CR 614.12).
/// Michelangelo, Weirdness to 11 (creatures), Ozolith, the Shattered Spire (artifacts and creatures) and Optimization Annex
/// (charge counters on artifacts) print it.
pub fn plus_one_counters_applies(
    q: &dyn Query,
    asker: &Asker,
    proposal: &Proposal,
    kind: CounterKind,
    types: &[CardType],
) -> bool {
    let Proposal::Counters(c) = proposal else { return false };
    c.controller == asker.controller
        && c.counts[kind as usize] > 0
        && (c.entering || q.is_on_battlefield(c.object))
        && types.iter().any(|&t| q.chars(c.object).is(t))
}

/// "If you would put one or more counters on a permanent or player, put twice that many of each of those kinds of
/// counters on that permanent or player instead" (CR 122.6, 614.1a): whether it replaces this event. Keyed to who puts
/// the counters, never to the recipient. Innkeeper's Talent (level 3) and Vorinclex, Monstrous Raider print it.
pub fn double_counters_applies(proposal: &Proposal, asker: &Asker) -> bool {
    match proposal {
        Proposal::Counters(c) => c.putter == asker.controller && c.counts.iter().any(|&n| n > 0),
        Proposal::PlayerCounters(c) => c.putter == asker.controller && c.counts().iter().any(|&n| n > 0),
        _ => false,
    }
}

/// ... twice that many of each kind.
pub fn double_counters_apply(proposal: &mut Proposal) {
    match proposal {
        Proposal::Counters(c) => {
            for n in c.counts.iter_mut().filter(|n| **n > 0) {
                *n *= 2;
            }
        }
        Proposal::PlayerCounters(c) => {
            for n in c.counts_mut() {
                *n *= 2;
            }
        }
        _ => {}
    }
}

/// "... that many plus one": one more counter of that kind. Each such effect applies once, so a second adds another.
pub fn plus_one_counters_apply(proposal: &mut Proposal, kind: CounterKind) {
    if let Proposal::Counters(c) = proposal {
        c.counts[kind as usize] += 1;
    }
}

/// "... that many plus one of each of those kinds of counters": one more of each kind being put, and none of a kind that
/// wasn't (CR 122.6, 614.1a), on a permanent or on a player, whichever the effect's condition let through. Each such effect
/// applies once (CR 614.5), so a second adds another. Doc Samson, Super Psychiatrist and Lae'zel, Vlaakith's Champion print
/// it.
pub fn plus_one_of_each_kind_apply(proposal: &mut Proposal) {
    match proposal {
        Proposal::Counters(c) => {
            for n in c.counts.iter_mut().filter(|n| **n > 0) {
                *n += 1;
            }
        }
        Proposal::PlayerCounters(c) => {
            for n in c.counts_mut() {
                if *n > 0 {
                    *n += 1;
                }
            }
        }
        _ => {}
    }
}

/// "If one or more tokens would be created under your control" (CR 111.1, 614.1a): whose they would be, not who makes
/// them. The condition of `DOUBLE_TOKENS`, Holo-Engineer and Quina, Qu Gourmet.
pub fn tokens_under_your_control(_: &dyn Query, asker: &Asker, proposal: &Proposal) -> bool {
    matches!(proposal, Proposal::TokenCreation(t) if t.controller == asker.controller && t.count > 0)
}

/// "If you would create one or more tokens" (CR 111.2, 614.1a): who creates them, whoever will control them - with an opponent's
/// Crafty Cutpurse they are yours to create and to own, and `tokens_under_your_control` is not true of them. Flitwing, Lyev Detective,
/// Jinnie Fay, Jetmir's Second and Tippy-Toe, Terrific Partner print it.
pub fn tokens_you_would_create(_: &dyn Query, asker: &Asker, proposal: &Proposal) -> bool {
    matches!(proposal, Proposal::TokenCreation(t) if t.creator == asker.controller && t.count > 0)
}

/// "If one or more artifact tokens would be created under your control" (CR 111.1, 614.1a): whose they would be, and what they
/// would be as created - a copy exception that makes one an artifact counts (CR 707.9b). The condition of Draconic Visitor and
/// Stridehangar Automaton. `tokens_under_your_control`, narrowed to artifacts.
pub fn artifact_tokens_under_your_control(q: &dyn Query, asker: &Asker, proposal: &Proposal) -> bool {
    tokens_under_your_control(q, asker, proposal)
        && matches!(proposal, Proposal::TokenCreation(t) if q.token_chars(t.token, t.copy).is(CardType::Artifact))
}

/// "If one or more creature tokens would be created under your control" (CR 111.1, 614.1a): tokens that are yours and, as they
/// would be created, creatures (a copy exception that makes one a creature counts, CR 707.9b). `tokens_under_your_control`,
/// narrowed to creatures. Ojer Taq, Deepest Foundation, Queen Allenal of Ruadach and Divine Visitation print it.
pub fn creature_tokens_under_your_control(q: &dyn Query, asker: &Asker, proposal: &Proposal) -> bool {
    tokens_under_your_control(q, asker, proposal)
        && matches!(proposal, Proposal::TokenCreation(t) if q.token_chars(t.token, t.copy).is(CardType::Creature))
}

/// "If you would create one or more [subtype] tokens" (CR 111.2, 614.1a): `tokens_you_would_create` that would have `subtype`, an artifact
/// type, as created - a copy that has it counts (CR 707.2). For Food, Bilbo, Fellow Conspirator; for Treasures, the condition below.
pub fn subtype_tokens_you_would_create(q: &dyn Query, asker: &Asker, proposal: &Proposal, subtype: Subtype) -> bool {
    tokens_you_would_create(q, asker, proposal)
        && matches!(proposal, Proposal::TokenCreation(t) if q.token_chars(t.token, t.copy).has_subtype(subtype))
}

/// "... that many [tokens] are created instead" (CR 614.1a, 111.1): as many of `token` as there would have been, the token the text of
/// the replacement's source names now (CR 612.4, 612.2a), as `plus_one`; what else the creating effect says of its tokens (tapped,
/// attacking, exiled later) holds of these. Divine Visitation, Draconic Visitor, Fisher's Talent, Holo-Engineer and Jinnie Fay,
/// Jetmir's Second print it.
pub fn become_tokens(q: &dyn Query, me: &Asker, creation: &mut TokenCreation, token: &'static CardDef) {
    creation.token = q.card_id(token);
    creation.copy = q.token_copy(creation.token, me.source);
}

/// "If you would create one or more Treasure tokens" (CR 111.2, 614.1a): who creates them, and what they would be as created - a
/// copy that is a Treasure counts (CR 707.2). The condition of Xorn and Jolene, the Plunder Queen, with `plus_a_treasure`.
/// `tokens_you_would_create`, narrowed to Treasures.
pub fn treasure_tokens_you_would_create(q: &dyn Query, asker: &Asker, proposal: &Proposal) -> bool {
    subtype_tokens_you_would_create(q, asker, proposal, Subtype::Treasure)
}

/// "... instead create that many Clue tokens" (CR 614.1a) as a replacement's `apply`: the tokens asked for are never created (CR 614.6);
/// a predefined Clue (CR 111.10f) is in place of each, under the words of the source's text (CR 612.4). What else the instruction says of
/// the tokens (tapped, attacking) still applies. It is not investigating (CR 701.16a). Academy Manufactor and Flitwing, Lyev Detective
/// print it; each lists `tokens::CLUE` in its `EXTRA`.
pub fn clues_instead(q: &dyn Query, me: &Asker, p: &mut Proposal) {
    if let Proposal::TokenCreation(t) = p {
        become_tokens(q, me, t, &crate::tokens::CLUE);
    }
}

/// "... instead create those tokens plus an additional Treasure token" (CR 614.1a): one Treasure (CR 111.10a) more in the same
/// event (`plus_one`). Xorn and Jolene, the Plunder Queen print it; each lists `tokens::TREASURE` in its `EXTRA`.
pub fn plus_a_treasure(q: &dyn Query, me: &Asker, _: &TokenCreation) -> Vec<Plus> {
    vec![plus_one(q, me, &crate::tokens::TREASURE)]
}

/// "... those tokens plus a [token] are created instead" (CR 614.1a): one `token` for the event (`Plus::one`), the token
/// the text of the replacement's source names now. "A token's subtypes and rules text are defined by the spell or ability
/// that created the token. A text-changing effect that affects a token can change these characteristics" (CR 612.4), and
/// the creature type that names a token is a word such an effect changes (CR 612.2a): Artificial Evolution turns Quina's
/// Frog into a Goblin. Its copy values are decided here, once (`Query::token_copy`), so no card can leave them out.
/// Peregrin Took, Quina, Qu Gourmet, Case of the Pilfered Proof and Worldwalker Helm print it.
pub fn plus_one(q: &dyn Query, me: &Asker, token: &'static CardDef) -> Plus {
    let id = q.card_id(token);
    Plus::one(id, q.token_copy(id, me.source))
}

/// "... those tokens plus that many [tokens] are created instead" (CR 614.1a): `count` of `token` for the group the effect
/// applied to (`Plus::that_many`), the token the text of the replacement's source names now (CR 612.4, 612.2a), as
/// `plus_one`. Chatterfang, Squirrel General (its Squirrels) and Academy Manufactor (a Food and a Treasure for each Clue)
/// print it.
pub fn plus_that_many(q: &dyn Query, me: &Asker, token: &'static CardDef, count: u32) -> Plus {
    let id = q.card_id(token);
    Plus::that_many(id, q.token_copy(id, me.source), count)
}

/// "... twice that many of those tokens are created instead." Plain arithmetic: the core hands an effect no more tokens than a
/// creation makes a player (`MOST_TOKENS_A_PLAYER_CONTROLS`, RX-11). Kaya, Geist Hunter applies it through an effect of its own.
pub fn twice_that_many_tokens(_: &dyn Query, _: &Asker, proposal: &mut Proposal) {
    if let Proposal::TokenCreation(t) = proposal {
        t.count *= 2;
    }
}

fn plus_one_counters_on_your_creatures(q: &dyn Query, asker: &Asker, proposal: &Proposal) -> bool {
    plus_one_counters_applies(q, asker, proposal, CounterKind::PlusOne, &[CardType::Creature])
}

/// "... that many plus one +1/+1 counters are put on it instead" (CR 122.6, 614.1a): one more +1/+1 counter, as a replacement's
/// apply. Hardened Scales (through `PLUS_ONE_COUNTERS_ON_YOUR_CREATURES`), Ozolith, the Shattered Spire and Caradora, Heart
/// of Alacria print it.
pub fn plus_one_counters_apply_to_proposal(_: &dyn Query, _: &Asker, proposal: &mut Proposal) {
    plus_one_counters_apply(proposal, CounterKind::PlusOne);
}

/// "... enters with an additional +1/+1 counter on it" (CR 614.1c, 122.6): the apply of a `ReplacementKind::ZoneChange` replacement
/// about another permanent entering. Bard Class, Blaster, Combat DJ (its modular 1), Deanna Troi, Psychic Counsel, Dragonstorm
/// Globe and Metallic Mimic print it.
pub fn enters_with_an_additional_plus_one_counter(_: &dyn Query, _: &Asker, proposal: &mut Proposal) {
    if let Proposal::ZoneChange(z) = proposal {
        z.counters[CounterKind::PlusOne as usize] += 1;
    }
}

/// "If one or more +1/+1 counters would be put on a creature you control, that many plus one +1/+1 counters are put on
/// it instead." Hardened Scales, Michelangelo, Weirdness to 11 and Yoshimaru, Beloved Companion print it. Each effect
/// applies once (CR 614.5), so each adds one.
pub const PLUS_ONE_COUNTERS_ON_YOUR_CREATURES: ReplacementDef = replacement(
    ReplacementKind::Counters,
    plus_one_counters_on_your_creatures,
    plus_one_counters_apply_to_proposal,
    "puts that many plus one +1/+1 counters instead",
);

/// "... twice that many +1/+1 counters are put on it instead" (CR 614.1a): the +1/+1 counters alone; counters of other
/// kinds put with them are left as they are. Corpsejack Menace, The Earth Crystal (`DOUBLE_PLUS_ONE_COUNTERS_ON_YOUR_CREATURES`)
/// and Primal Vigor, whose creatures are anyone's, apply it.
pub fn twice_that_many_plus_one_counters(_: &dyn Query, _: &Asker, proposal: &mut Proposal) {
    if let Proposal::Counters(c) = proposal {
        c.counts[CounterKind::PlusOne as usize] *= 2;
    }
}

/// "If one or more +1/+1 counters would be put on a creature you control, twice that many +1/+1 counters are put on it
/// [that creature] instead" (CR 122.6, 614.1a): on a creature its controller controls, or one entering under them with
/// counters, whoever puts them. Each applies once (CR 614.5), so two make four times as many. Corpsejack Menace and The
/// Earth Crystal print it.
pub const DOUBLE_PLUS_ONE_COUNTERS_ON_YOUR_CREATURES: ReplacementDef = replacement(
    ReplacementKind::Counters,
    plus_one_counters_on_your_creatures,
    twice_that_many_plus_one_counters,
    "puts twice that many +1/+1 counters instead",
);

/// "If one or more tokens would be created under your control, twice that many of those tokens are created instead."
/// Elspeth, Storm Slayer and Exalted Sunborn print it; Anointed Procession, Parallel Lives and Doubling Season print it
/// as "If an effect would create one or more tokens under your control, it creates twice that many of those tokens
/// instead", the same rule: only effects create tokens (CR 111.1).
pub const DOUBLE_TOKENS: ReplacementDef =
    replacement(ReplacementKind::TokenCreation, tokens_under_your_control, twice_that_many_tokens, "twice that many tokens are created");

/// "As long as this permanent is attached to a permanent, the first time you would create one or more tokens each turn"
/// (CR 111.2, 614.1a): this turn's first creation of yours, whoever will control the tokens. What was created earlier this turn is read from the
/// history (a token created as a copy of a permanent spell is not created, CR 111.13), and a creation the player declined to
/// replace still used the turn's first time up. Mirrormind Crown (equipped creature) and Moonlit Meditation (enchanted permanent).
pub fn first_tokens_you_would_create_this_turn_while_attached(q: &dyn Query, me: &Asker, p: &Proposal) -> bool {
    if !matches!(p, Proposal::TokenCreation(t) if t.creator == me.controller) || q.attached_to(me.source).is_none() {
        return false;
    }
    !crate::history::created_a_token_this_turn(q, me.controller)
}

/// "... you may instead create that many tokens that are copies of the permanent it is attached to": the same count, each a copy
/// of that permanent's copiable values (CR 707.2) - a token's own characteristics if it is one, what it copies if it is a copy.
pub fn copies_of_the_attached_permanent(q: &dyn Query, me: &Asker, p: &mut Proposal) {
    let (Proposal::TokenCreation(t), Some(permanent)) = (p, q.attached_to(me.source)) else { return };
    let values = q.copiable_values(permanent);
    t.token = values.card;
    t.copy = Some(values);
}

fn buyback_applies(q: &dyn Query, asker: &Asker, proposal: &Proposal) -> bool {
    matches!(proposal, Proposal::ZoneChange(z)
        if z.object == asker.source
            && z.reason == ZoneReason::Resolve
            && z.to.is(ZoneKind::Graveyard)
            && q.obj(asker.source).kicked > 0)
}

/// "... [put it into / return it to] its owner's hand instead" (CR 614.1a) as the `apply` of a `replacement(ReplacementKind::ZoneChange,
/// ..)`: the object goes to its owner's hand in place of the zone it would have gone to. Buyback (`BUYBACK`) and Firestorm
/// Phoenix print it.
pub fn owners_hand_instead_apply(q: &dyn Query, _: &Asker, proposal: &mut Proposal) {
    if let Proposal::ZoneChange(z) = proposal {
        z.to = Zone::hand(q.obj(z.object).owner);
    }
}

/// Buyback's second half (CR 702.27a): "If the buyback cost was paid, put this spell into its owner's hand instead of
/// into that player's graveyard as it resolves." The cost is the card's `kicker`; only the resolution move is
/// replaced, so a countered spell goes to the graveyard. Corpse Dance, Capsize and Lava Burst print buyback.
pub const BUYBACK: ReplacementDef = replacement(ReplacementKind::ZoneChange, buyback_applies, owners_hand_instead_apply, "returned to its owner's hand by buyback")
    .own_everywhere();

/// "If a spell or ability an opponent controls causes you to discard this card" (CR 614.1a, 701.9a) as the `applies` of a
/// `replacement(ReplacementKind::ZoneChange, ..)` on the card itself: the discard of this card, from its owner's hand, that a spell
/// or ability an opponent of its owner controls causes (`Query::effect_controller`) - a replacement effect's discard being caused by
/// that effect's controller (CR 609.1: an opponent's Chains of Mephistopheles replacing a draw of its owner's own spell). Its own
/// discard cost, a spell or ability its owner controls, or the turn's cleanup leave it to go to the graveyard. Wilt-Leaf Liege and
/// Obstinate Baloth print it.
pub fn opponent_causes_discard_of_this(q: &dyn Query, asker: &Asker, proposal: &Proposal) -> bool {
    matches!(proposal, Proposal::ZoneChange(z)
        if z.object == asker.source
            && z.reason == ZoneReason::Discard
            && z.from.is(ZoneKind::Hand)
            && z.to.is(ZoneKind::Graveyard)
            && q.effect_controller().is_some_and(|by| q.state().opponents(q.obj(asker.source).owner).any(|opponent| opponent == by)))
}

/// "... put it onto the battlefield instead of putting it into your graveyard" (CR 614.1a) as the `apply` of a
/// `replacement(ReplacementKind::ZoneChange, ..)`: the object enters the battlefield in place of the graveyard, under its owner's
/// control (CR 110.2). Wilt-Leaf Liege and Obstinate Baloth print it, with `opponent_causes_discard_of_this` as the `applies`.
pub fn put_onto_the_battlefield_instead_apply(q: &dyn Query, _: &Asker, proposal: &mut Proposal) {
    if let Proposal::ZoneChange(z) = proposal {
        let owner = q.obj(z.object).owner;
        z.to = Zone::BATTLEFIELD;
        z.controller = owner;
    }
}

/// "If this creature would die" (CR 614.1a, 700.4) as a permanent's own replacement: this permanent moving from the
/// battlefield to a graveyard, however it would - destroyed, sacrificed, or put there by a state-based action. Firestorm
/// Phoenix, Gloomshrieker, Gravebane Zombie and Nissa's Chosen print it.
pub fn this_would_die(_: &dyn Query, asker: &Asker, proposal: &Proposal) -> bool {
    matches!(proposal, Proposal::ZoneChange(z)
        if z.object == asker.source && z.from.is(ZoneKind::Battlefield) && z.to.is(ZoneKind::Graveyard))
}

/// "If [this permanent] would be put into a graveyard" or "[this card] ... from anywhere" (CR 614.1a): its own move to a graveyard,
/// whatever the zone it leaves. A card's ability that says "from anywhere" functions wherever the card is (CR 113.6b), so such a
/// replacement is also `own_everywhere`; Pulmonic Sliver's is of a permanent.
pub fn this_would_be_put_into_a_graveyard(_: &dyn Query, asker: &Asker, proposal: &Proposal) -> bool {
    matches!(proposal, Proposal::ZoneChange(z) if z.to.is(ZoneKind::Graveyard) && z.object == asker.source)
}

/// "... put it on top of its owner's library instead" (CR 614.1a, 400.3): a card that arrives in a library with nothing said of where
/// goes on top. The card leaves in the same event it would have been put into the graveyard in, and it is not revealed. Gravebane
/// Zombie and Pulmonic Sliver print it.
pub fn top_of_its_owners_library_instead_apply(q: &dyn Query, _: &Asker, proposal: &mut Proposal) {
    if let Proposal::ZoneChange(z) = proposal {
        z.to = Zone::library(q.obj(z.object).owner);
    }
}

/// "... put it on the bottom of its owner's library instead" (CR 614.1a, 400.3), whoever controls it. Nissa's Chosen and Wheel of Sun
/// and Moon, which also reveals it, print it.
pub fn bottom_of_its_owners_library_instead_apply(q: &dyn Query, asker: &Asker, proposal: &mut Proposal) {
    top_of_its_owners_library_instead_apply(q, asker, proposal);
    if let Proposal::ZoneChange(z) = proposal {
        z.bottom = true;
    }
}

/// "... exile it instead" (CR 614.1a) as the `apply` of a permanent's `replacement(ReplacementKind::ZoneChange, ..)`: the
/// object goes to the exile zone of the player whose zone it was headed for, in place of the zone it would have gone to.
/// Rest in Peace and Garruk, Veiled Butcher print it.
pub fn exile_instead_apply(_: &dyn Query, _: &Asker, proposal: &mut Proposal) {
    if let Proposal::ZoneChange(z) = proposal {
        z.to = Zone::exile(z.to.player);
    }
}

/// "... exile it instead" by a permanent that has an ability referring to the cards "exiled with" it, as the `apply` of a
/// replacement it prints: `exile_instead_apply`, and the card is exiled with the permanent (CR 607.2b, 406.6;
/// `ZoneChange::exiled_with`) by the text the effect is printed in, as the object it is now, so a permanent that leaves and
/// returns finds none of them (CR 400.7). Valgavoth, Terror Eater, Gisa, Glorious Resurrector and Void Maw print it.
pub fn exile_instead_linked_apply(q: &dyn Query, asker: &Asker, proposal: &mut Proposal) {
    exile_instead_apply(q, asker, proposal);
    if let Proposal::ZoneChange(z) = proposal {
        z.exiled_with = Some(q.linked_to(asker));
    }
}

/// The spell's card going to a graveyard as the last step of its resolution (CR 608.2n); one countered, by an effect or by the
/// game rules for want of a legal target, goes to the graveyard as usual (CR 701.6a, 608.2b).
fn it_would_go_to_a_graveyard_as_it_resolves(_: &dyn Query, _: &Asker, spell: ObjectId, proposal: &Proposal) -> bool {
    matches!(proposal, Proposal::ZoneChange(z)
        if z.object == spell && z.is_card && z.to.is(ZoneKind::Graveyard) && z.reason == ZoneReason::Resolve)
}

fn exile_instead_linked_apply_granted(q: &dyn Query, asker: &Asker, _: ObjectId, proposal: &mut Proposal) {
    exile_instead_linked_apply(q, asker, proposal);
}

/// "Exile it instead of putting it into a graveyard as it resolves" (CR 614.1a, 607.2b), of a spell a triggered ability is about, by
/// a permanent with an ability that refers to the cards exiled with it. List it first among the card's `granted_replacements` and
/// make the effect with `exile_it_with_this_as_it_resolves`. Rod of Absorption and River Song's Diary print it.
pub const EXILED_WITH_THIS_AS_IT_RESOLVES: GrantedReplacementDef = granted_replacement(
    ReplacementKind::ZoneChange,
    it_would_go_to_a_graveyard_as_it_resolves,
    exile_instead_linked_apply_granted,
    "exiled instead of put into a graveyard",
)
.text("exile it instead of putting it into a graveyard as it resolves.");

/// Makes the resolving ability's card's first granted replacement (`EXILED_WITH_THIS_AS_IT_RESOLVES`) about the spell the ability is
/// about, for as long as that spell is on the stack (CR 611.2c). Rod of Absorption and River Song's Diary use it.
pub fn exile_it_with_this_as_it_resolves(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Object(spell) = item.subject else { return Ok(()) };
    let effect = EffectKind::Replacement { card: item.ability.card, index: 0, to: Target::None, into: Target::None, value: 0 };
    g.add_effect(item.object, spell, effect, Duration::Indefinite);
    Ok(())
}

/// "If a creature would enter and it wasn't cast" (CR 614.1a, 614.12), as a granted replacement's `applies`: anything that would
/// exist on the battlefield as a creature, a token included (CR 111.1), but the permanent a spell that was cast becomes (CR 608.3a),
/// from whatever zone and for whatever cost it was cast. A spell that was cast becomes a permanent only as it resolves
/// (`ZoneReason::Resolve`): a card a counterspell puts onto the battlefield from the stack did not enter so. The token a
/// copy of a creature spell becomes was not cast, unless the copy itself was (CR 707.10, 707.12).
/// Hallowed Moonlight prints it.
pub fn uncast_creature_would_enter(q: &dyn Query, _: &Asker, _: ObjectId, proposal: &Proposal) -> bool {
    let Proposal::ZoneChange(z) = proposal else { return false };
    z.to.is(ZoneKind::Battlefield)
        && q.chars(z.object).is(CardType::Creature)
        && (z.reason != ZoneReason::Resolve || q.obj(z.object).token && crate::history::cast_of(q, z.object).is_none())
}

/// "If a nontoken creature would enter and it wasn't cast": `uncast_creature_would_enter` of a creature that is no token.
/// Mistcaller prints it for a turn, and Containment Priest for as long as it is on the battlefield.
pub fn uncast_nontoken_creature_would_enter(q: &dyn Query, asker: &Asker, object: ObjectId, proposal: &Proposal) -> bool {
    uncast_creature_would_enter(q, asker, object, proposal) && matches!(proposal, Proposal::ZoneChange(z) if !q.obj(z.object).token)
}

/// "Exile it instead" of something that would enter, as the `apply` beside the two above: it goes to its owner's exile zone,
/// whoever would have controlled it.
pub fn exiled_instead_of_entering(q: &dyn Query, _: &Asker, _: ObjectId, proposal: &mut Proposal) {
    if let Proposal::ZoneChange(z) = proposal {
        z.to = Zone::exile(q.obj(z.object).owner);
    }
}

/// "If a card would be put into an opponent's graveyard from anywhere" (CR 614.1a, 400.3): a card, not a token or a copy of a
/// spell (CR 108.2), going to the graveyard of a player who is an opponent of the effect's controller, from any zone - a
/// spell resolving or countered, a creature dying, a discard, a mill. "An opponent's graveyard" is the destination's owner,
/// whoever controlled the card. Leyline of the Void, Dauthi Voidwalker and Valgavoth, Terror Eater print it.
pub fn card_to_an_opponents_graveyard(q: &dyn Query, asker: &Asker, proposal: &Proposal) -> bool {
    matches!(proposal, Proposal::ZoneChange(z)
        if z.is_card
            && z.to.is(ZoneKind::Graveyard)
            && q.state().opponents(asker.controller).any(|opponent| opponent == z.to.player))
}

/// "If a card or token would be put into your graveyard from anywhere" (CR 614.1a, 400.3): a card or a token (a copy of a spell
/// is neither, CR 108.2, 111.1) bound for the graveyard of this ability's controller, whoever owns it or controlled it. Emet-Selch's
/// back face Hades, Sorcerer of Eld and Festival of Embers print it.
pub fn card_or_token_to_your_graveyard(q: &dyn Query, asker: &Asker, proposal: &Proposal) -> bool {
    matches!(proposal, Proposal::ZoneChange(z)
        if z.to.is(ZoneKind::Graveyard) && z.to.player == asker.controller && (z.is_card || q.obj(z.object).token))
}

/// "If a spell cast this way would be put into your graveyard" (CR 614.1a): the condition of a replacement effect about the spell a
/// permission cast (`GrantedWay::spell_replacement`), so only that spell's move from the stack (CR 400.7) into the graveyard of the
/// permission's controller ("your graveyard") is changed. Another card put into the graveyard meanwhile, such as a creature
/// sacrificed as an additional cost, is not. It is made as the spell is put on the stack (CR 601.2a), so it applies though the
/// permission's source has left. Maestros Ascendancy and Jaya Ballard's emblem print it.
pub fn cast_spell_would_go_to_your_graveyard(_: &dyn Query, asker: &Asker, affected: ObjectId, proposal: &Proposal) -> bool {
    matches!(proposal, Proposal::ZoneChange(z) if z.object == affected && z.is_card && z.from.is(ZoneKind::Stack) && z.to == Zone::graveyard(asker.controller))
}

/// "If a card would be put into your graveyard from anywhere" (CR 614.1a, 111.1): a card, so not a token, headed for the graveyard of the
/// effect's controller. Yawgmoth's Agenda and Forbidden Crypt print it, each exiling the card instead (`exile_instead_apply`).
pub fn card_would_be_put_into_your_graveyard(_: &dyn Query, asker: &Asker, proposal: &Proposal) -> bool {
    matches!(proposal, Proposal::ZoneChange(z) if z.is_card && z.to == Zone::graveyard(asker.controller))
}

/// "If a nontoken creature an opponent controls would die" (CR 614.1a, 700.4, 111.1): `opponents_creature_would_die`, of a
/// creature that is not a token. Kalitas, Traitor of Ghet, The Darkness Crystal, Draugr Necromancer and Valentin, Dean of the
/// Vein print it.
pub fn opponents_nontoken_creature_would_die(q: &dyn Query, asker: &Asker, proposal: &Proposal) -> bool {
    opponents_creature_would_die(q, asker, proposal) && matches!(proposal, Proposal::ZoneChange(z) if !q.obj(z.object).token)
}

/// "If a creature an opponent controls would die" (CR 614.1a, 700.4): a creature controlled by an opponent of this
/// effect's controller, moving from the battlefield to a graveyard. A token is a creature too. Garruk, Vren and Malicious
/// Eclipse (for the turn, as a granted replacement) read it.
pub fn opponents_creature_would_die(q: &dyn Query, asker: &Asker, proposal: &Proposal) -> bool {
    matches!(proposal, Proposal::ZoneChange(z)
        if z.from.is(ZoneKind::Battlefield)
            && z.to.is(ZoneKind::Graveyard)
            && q.chars(z.object).is(CardType::Creature)
            && q.state().opponents(asker.controller).any(|o| o == q.controller(z.object)))
}

/// "If a creature an opponent controls would die, exile it instead." as a permanent's static replacement effect.
/// Garruk, Veiled Butcher and Vren, the Relentless print it.
pub const OPPONENTS_CREATURES_EXILED_INSTEAD_OF_DYING: ReplacementDef = replacement(
    ReplacementKind::ZoneChange,
    opponents_creature_would_die,
    exile_instead_apply,
    "exiles a creature an opponent controls instead of letting it die",
);

fn exile_instead_of_dying_applies(_: &dyn Query, _: &Asker, affected: ObjectId, proposal: &Proposal) -> bool {
    matches!(proposal, Proposal::ZoneChange(z)
        if z.object == affected && z.from.is(ZoneKind::Battlefield) && z.to.is(ZoneKind::Graveyard))
}

fn creature_exile_instead_of_dying_applies(q: &dyn Query, asker: &Asker, affected: ObjectId, proposal: &Proposal) -> bool {
    exile_instead_of_dying_applies(q, asker, affected, proposal) && q.chars(affected).is(CardType::Creature)
}

/// `exile_instead_apply` as the `apply` of a `granted_replacement`, which is also told the object it is about. Suplex, Mawloc
/// and Yawgmoth's Will's resolved effects print it.
pub fn exile_instead_apply_granted(q: &dyn Query, asker: &Asker, _: ObjectId, proposal: &mut Proposal) {
    exile_instead_apply(q, asker, proposal);
}

/// "If a creature would die this turn, exile it instead" (CR 614.1a, 700.4): the granted replacement's `applies` for every creature
/// of any controller, a token included (CR 111.1), moving from the battlefield to a graveyard, read whenever it would die, so a
/// creature that enters later this turn is covered too. Flaying Tendrils, Malicious Malfunction and Cry of the Carnarium print it.
pub fn creature_would_die_this_turn(q: &dyn Query, _: &Asker, _: ObjectId, proposal: &Proposal) -> bool {
    matches!(proposal, Proposal::ZoneChange(z)
        if z.from.is(ZoneKind::Battlefield) && z.to.is(ZoneKind::Graveyard) && q.chars(z.object).is(CardType::Creature))
}

fn the_spell_would_go_to_a_graveyard(_: &dyn Query, _: &Asker, spell: ObjectId, proposal: &Proposal) -> bool {
    matches!(proposal, Proposal::ZoneChange(z) if z.object == spell && z.from.is(ZoneKind::Stack) && z.to.is(ZoneKind::Graveyard))
}

/// "If a spell cast this way would be put into a graveyard, exile it instead" (CR 614.1a, 608.2n, 701.6a): any graveyard, as the spell
/// resolves or as it is countered. A way's `spell_replacement`. Bösium Strip and Urabrask's The Great Work print it.
pub const SPELL_EXILED_INSTEAD_OF_A_GRAVEYARD: GrantedReplacementDef = granted_replacement(
    ReplacementKind::ZoneChange,
    the_spell_would_go_to_a_graveyard,
    exile_instead_apply_granted,
    "exiled instead of put into a graveyard",
)
.text("If a spell cast this way would be put into a graveyard, exile it instead.");

/// "If that creature would die this turn, exile it instead" (CR 614.1a, 700.4, 611.2c): a replacement effect the spell or
/// ability makes about one object for the turn, not an ability the creature gains. "Dies" means a move from the battlefield
/// to a graveyard (CR 700.4); the bound object remains covered after losing its creature type, but not when returned to hand.
/// List it among a card's `granted_replacements`
/// and make the effect with `exile_if_it_would_die` before anything can kill the creature. Suplex and Mawloc print it.
pub const EXILE_INSTEAD_OF_DYING: GrantedReplacementDef =
    granted_replacement(ReplacementKind::ZoneChange, exile_instead_of_dying_applies, exile_instead_apply_granted, "exiled instead of dying");

/// "If a creature dealt damage this way would die this turn, exile it instead" (CR 614.1a, 700.4): the caller records the
/// actual damaged permanent, and this open creature restriction is checked when it would die. Anger of the Gods,
/// Red Sun's Zenith and Yamabushi's Flame print it. A damaged planeswalker that becomes a creature can qualify later.
pub const CREATURE_EXILED_INSTEAD_OF_DYING: GrantedReplacementDef =
    granted_replacement(ReplacementKind::ZoneChange, creature_exile_instead_of_dying_applies, exile_instead_apply_granted, "exiles a damaged creature instead of letting it die");

/// Makes the caller's granted exile replacement (the resolving spell or ability's card's replacement number `index`) about `creature` until
/// end of turn. It names the object, so it does not follow the creature if it leaves and returns as a new object (CR 400.7).
pub fn exile_if_it_would_die(g: &mut dyn Game, item: &StackItem, index: u8, creature: ObjectId) {
    g.add_effect(item.object, creature, EffectKind::Replacement { card: item.ability.card, index, to: Target::None, into: Target::None, value: 0 }, Duration::EndOfTurn);
}

/// "[This] deals `amount` damage to [the target in `slot`]. If a permanent (or a creature) dealt damage this way would die
/// this turn, exile it instead" (CR 120.3, 614.1a, 700.4, 611.2c): the permanents are read from the damage events, so damage
/// that was prevented names none and a redirection (CR 614.9) names the permanent the damage was dealt to, not the one aimed
/// at. A player dealt damage is none. It covers any way the permanent would die, not only lethal damage. Nothing happens to a
/// target that is no longer legal (CR 608.2b). The card lists the replacement first among its `granted_replacements`:
/// `EXILE_INSTEAD_OF_DYING` for "a permanent", `CREATURE_EXILED_INSTEAD_OF_DYING` for "a creature". Chandra, Awakened
/// Inferno, Spikefield Hazard, Torch the Tower, Demonfire and Touch of the Void print it.
pub fn damage_target_exiling_what_would_die(g: &mut dyn Game, item: &StackItem, slot: usize, amount: u32) {
    let before = g.history().head() as usize;
    crate::damage_target(g, item, slot, amount);
    let dealt = crate::history::permanents_dealt_damage_by(g.history(), item.object, before);
    g.end_sentence();
    instruction(g, |g| {
        for permanent in dealt {
            exile_if_it_would_die(g, item, 0, permanent);
        }
    });
}

/// "If a creature dealt damage by [`source`] this turn would die" (CR 614.1a, 120.3, 700.4), for a permanent's replacement: a
/// creature moving from the battlefield to a graveyard that `source` dealt damage to this turn. Kumano's Blessing asks it of the
/// creature it enchants, and `CREATURES_DEALT_DAMAGE_BY_THIS_EXILED_INSTEAD_OF_DYING` of the permanent itself.
pub fn creature_dealt_damage_by_would_die(q: &dyn Query, source: ObjectId, proposal: &Proposal) -> bool {
    matches!(proposal, Proposal::ZoneChange(z)
        if z.from.is(ZoneKind::Battlefield)
            && z.to.is(ZoneKind::Graveyard)
            && q.chars(z.object).is(CardType::Creature)
            && crate::history::was_dealt_damage_by_this_turn(q.history(), z.object, source))
}

fn creature_dealt_damage_by_this_would_die(q: &dyn Query, asker: &Asker, proposal: &Proposal) -> bool {
    creature_dealt_damage_by_would_die(q, asker.source, proposal)
}

/// "If a creature dealt damage by this permanent this turn would die, exile it instead" as a permanent's static replacement.
/// Kumano, Master Yamabushi, Kumano's Pupils, Frostwielder and Incendiary Oracle print it.
pub const CREATURES_DEALT_DAMAGE_BY_THIS_EXILED_INSTEAD_OF_DYING: ReplacementDef = replacement(
    ReplacementKind::ZoneChange,
    creature_dealt_damage_by_this_would_die,
    exile_instead_apply,
    "exiles a creature dealt damage by this creature this turn instead of letting it die",
);

/// "Until end of turn, if [something would happen], ..." or "The next time [it] would happen this turn, ..." (CR 611.2a, 614.1a):
/// makes the first of the card's `granted_replacements` for the ability's controller, about no one object, until end of turn. It
/// outlasts its source, and each resolution makes one more. Aegis of Honor, Blood of the Martyr, Crafty Cutpurse, Deep Water, Gather
/// Specimens, Prairie Dog, Stunning Reversal and Words of Worship print it.
pub fn make_replacement_this_turn(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let rule = EffectKind::ReplacementRule { card: item.ability.card, index: 0, value: 0, player: None };
    g.add_player_effect(item.controller, item.object, rule, Duration::EndOfTurn);
    Ok(())
}

/// "The next time [something would happen to] target creature this turn, ... instead" (CR 611.2a, 614.1a): makes the first of the card's
/// `granted_replacements` about the ability's only target, until end of turn. It names the object, so it does not follow a creature that
/// leaves and returns (CR 400.7). Nothing happens to a target that is no longer legal (CR 608.2b). Debt of Loyalty and Kill-Suit
/// Cultist print it.
pub fn make_replacement_about_target_this_turn(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(target) = crate::targets::object(g, item, 0) else { return Ok(()) };
    let kind = EffectKind::Replacement { card: item.ability.card, index: 0, to: Target::None, into: Target::None, value: 0 };
    g.add_effect(item.object, target, kind, Duration::EndOfTurn);
    Ok(())
}

/// Which permanents `opponents_enter_tapped` taps: a bit set of these.
pub mod enter_tapped {
    pub const CREATURES: u8 = 1;
    pub const ARTIFACTS: u8 = 2;
    pub const NONBASIC_LANDS: u8 = 4;
    pub const LANDS: u8 = 8;
}

/// Whether `proposal` is a permanent of one of the `WHICH` kinds entering the battlefield untapped, judged as it would exist
/// there (CR 614.12); the part of the condition `opponents_enter_tapped` and `permanents_enter_tapped` share.
fn untapped_entry_of_kind<const WHICH: u8>(q: &dyn Query, proposal: &Proposal) -> Option<PlayerId> {
    let Proposal::ZoneChange(z) = proposal else { return None };
    let c = q.chars(z.object);
    let kind = (WHICH & enter_tapped::CREATURES != 0 && c.is(CardType::Creature))
        || (WHICH & enter_tapped::ARTIFACTS != 0 && c.is(CardType::Artifact))
        || (WHICH & enter_tapped::NONBASIC_LANDS != 0 && c.is(CardType::Land) && !c.supertypes.basic)
        || (WHICH & enter_tapped::LANDS != 0 && c.is(CardType::Land));
    (z.to.is(ZoneKind::Battlefield) && !z.tapped && kind).then_some(z.controller)
}

/// The condition of `opponents_enter_tapped`, also for an effect that lasts a while (CR 611.2): Cone of Cold's "until your next turn".
pub fn opponents_enter_tapped_applies<const WHICH: u8>(q: &dyn Query, asker: &Asker, proposal: &Proposal) -> bool {
    untapped_entry_of_kind::<WHICH>(q, proposal).is_some_and(|controller| controller != asker.controller)
}

fn permanents_enter_tapped_applies<const WHICH: u8>(q: &dyn Query, _: &Asker, proposal: &Proposal) -> bool {
    untapped_entry_of_kind::<WHICH>(q, proposal).is_some()
}

pub fn opponents_enter_tapped_apply(_: &dyn Query, _: &Asker, proposal: &mut Proposal) {
    if let Proposal::ZoneChange(z) = proposal {
        z.tapped = true;
    }
}

/// "[Creatures / artifacts and creatures / nonbasic lands / artifacts, creatures, and lands] your opponents control enter tapped" (CR 614.1d): the
/// object is judged as it would exist on the battlefield (CR 614.12), under the player it enters under (CR 110.2a).
/// `WHICH` is a set of `enter_tapped` bits. Authority of the Consuls (creatures), Spider-Woman, Stunning Savior
/// (artifacts and creatures), Archon of Emeria (nonbasic lands), and Kismet, Frozen Aether and Loxodon Gatekeeper
/// (artifacts, creatures, and lands) print it.
pub const fn opponents_enter_tapped<const WHICH: u8>(hint: &'static str) -> ReplacementDef {
    replacement(ReplacementKind::ZoneChange, opponents_enter_tapped_applies::<WHICH>, opponents_enter_tapped_apply, hint)
}

/// "[Artifacts and lands / nonbasic lands] enter tapped" (CR 614.1d), whoever controls them: `opponents_enter_tapped` without
/// the opponents filter, the object judged as it would exist on the battlefield (CR 614.12). `WHICH` is a set of
/// `enter_tapped` bits. Root Maze (artifacts and lands) and Zhao, the Moon Slayer (nonbasic lands) print it.
pub const fn permanents_enter_tapped<const WHICH: u8>(hint: &'static str) -> ReplacementDef {
    replacement(ReplacementKind::ZoneChange, permanents_enter_tapped_applies::<WHICH>, opponents_enter_tapped_apply, hint)
}

/// "If you would gain life" (CR 119.10, 614.1a): a gain of life by the effect's controller. Zero is no gain.
fn you_would_gain_life(_: &dyn Query, asker: &Asker, proposal: &Proposal) -> bool {
    matches!(proposal, Proposal::LifeChange(l) if l.player == asker.controller && l.amount > 0)
}

/// "... draw that many cards instead" (CR 614.6): none of the life is gained.
fn no_life_is_gained(_: &dyn Query, _: &Asker, proposal: &mut Proposal) {
    if let Proposal::LifeChange(l) = proposal {
        l.amount = 0;
    }
}

/// "... draw that many cards instead" (CR 121.2, 614.1a): as many as the life each gain would have been, as the effects applied before it
/// left it (CR 616.1f).
fn draw_that_many_cards(g: &mut dyn Game, asker: &Asker, gains: &[Replaced]) -> Vec<Together> {
    for gain in gains {
        if let Proposal::LifeChange(l) = gain.before {
            g.draw(asker.controller, l.amount.unsigned_abs());
        }
    }
    Vec::new()
}

/// "If you would gain life, draw that many cards instead." (CR 614.1a, 119.10): a permanent's whole replacement effect. Lich and Nefarious
/// Lich print it.
pub const DRAW_INSTEAD_OF_GAINING_LIFE: ReplacementDef =
    replacement(ReplacementKind::LifeChange, you_would_gain_life, no_life_is_gained, "If you would gain life, draw that many cards instead.").then(draw_that_many_cards);

/// "... twice that much life instead": the change of life, a gain or a loss, is twice as much. Bloodletter of Aclazotz and Selenia's
/// Curse print it of a loss.
pub fn twice_that_much_life(_: &dyn Query, _: &Asker, proposal: &mut Proposal) {
    if let Proposal::LifeChange(l) = proposal {
        l.amount = l.amount.saturating_mul(2);
    }
}

fn that_much_life_plus_one(_: &dyn Query, _: &Asker, proposal: &mut Proposal) {
    if let Proposal::LifeChange(l) = proposal {
        l.amount = l.amount.saturating_add(1);
    }
}

/// "If you would draw a card while your library has no cards in it": one draw (CR 121.1), judged before any card is moved,
/// with nothing left to draw (CR 121.6a): a library holding only a token has no cards in it (CR 108.2b). The `applies` of Laboratory Maniac's and Jace, Wielder of Mysteries's replacement
/// (`WIN_INSTEAD_OF_DRAWING_FROM_AN_EMPTY_LIBRARY`) and of Living Conundrum's, which skips the draw instead.
pub fn you_would_draw_from_nothing(q: &dyn Query, asker: &Asker, proposal: &Proposal) -> bool {
    matches!(proposal, Proposal::Draw(d) if d.player == asker.controller && q.state().library_top(d.player).is_none())
}

/// "If you would roll one or more dice" (CR 614.1a, 706.6): the effect's controller. The rest, one die more and the lowest ignored, is
/// `DiceRule`'s. Pixie Guide, Wyll, Blade of Frontiers and Barbarian Class print it.
pub fn you_would_roll(_: &dyn Query, asker: &Asker, player: PlayerId) -> bool {
    player == asker.controller
}

/// "... instead": the card is not drawn (CR 614.6), what the effect does in its place being its `then`. The `apply` of every
/// replacement effect that replaces one draw (CR 121.6): Laboratory Maniac's, Notion Thief's, Thought Reflection's, dredge's.
pub fn instead_of_drawing(_: &dyn Query, _: &Asker, proposal: &mut Proposal) {
    if let Proposal::Draw(d) = proposal {
        d.replaced = true;
    }
}

/// "... and you draw a card" (CR 614.6), the `then` of a replacement effect: the draw of its controller, which every draw replacement
/// effect that has not yet had its opportunity at the event it replaced meets (CR 614.5). Notion Thief, Plagiarize and Leader,
/// Super-Genius print it.
pub fn you_draw_a_card(g: &mut dyn Game, asker: &Asker, _: &[Replaced]) -> Vec<Together> {
    g.draw(asker.controller, 1);
    Vec::new()
}

/// "If you would draw a card" (CR 121.6, 614.1a): one draw of the effect's controller, judged as it is about to be made
/// (CR 121.2), so each draw of an instruction to draw several is replaced on its own; an empty library is no matter
/// (CR 121.6a). Thought Reflection, Underrealm Lich and Abundance print it.
pub fn you_would_draw_a_card(_: &dyn Query, asker: &Asker, proposal: &Proposal) -> bool {
    matches!(proposal, Proposal::Draw(d) if d.player == asker.controller)
}

fn granted_you_would_draw_a_card(q: &dyn Query, asker: &Asker, _: ObjectId, proposal: &Proposal) -> bool {
    you_would_draw_a_card(q, asker, proposal)
}

fn granted_instead_of_drawing(q: &dyn Query, asker: &Asker, _: ObjectId, proposal: &mut Proposal) {
    instead_of_drawing(q, asker, proposal);
}

/// "The next time you would draw a card this turn, [...] instead" (CR 121.6, 614.1a): the first draw of the effect's controller
/// after it was made, which uses the effect up, an empty library being no matter (CR 121.6a). What happens in the draw's place is
/// the card's `.then(...)`, and `make_replacement_this_turn` makes the effect. Aladdin's Lamp, Mangara's Tome, Ring of Ma'rûf and
/// Words of War, Wind and Worship print it.
pub const fn next_draw_this_turn_instead(hint: &'static str) -> GrantedReplacementDef {
    granted_replacement(ReplacementKind::Draw, granted_you_would_draw_a_card, granted_instead_of_drawing, hint).once()
}

/// "If you would draw a card, draw two cards instead." (CR 121.6, 614.1a) Thought Reflection and Mr. Spock, Science Officer print this.
/// The two resulting draws are each considered by other draw replacements (CR 614.5), but not by this effect again;
/// a second copy of this effect can therefore turn one draw into four.
pub const DRAW_TWO_INSTEAD: ReplacementDef =
    replacement(ReplacementKind::Draw, you_would_draw_a_card, instead_of_drawing, "draws two cards instead").draws(2);

/// "If an opponent would draw a card except the first one they draw in each of their draw steps" (CR 121.6, 614.1a): one
/// draw, judged as it is about to be made (CR 121.2), by an opponent of the effect's controller, unless it would be the first
/// card that player draws in their own draw step (a draw replaced before it was not drawn, CR 614.6). Hullbreacher and
/// Notion Thief print it.
pub fn opponent_would_draw_except_first_in_draw_step(q: &dyn Query, asker: &Asker, proposal: &Proposal) -> bool {
    matches!(proposal, Proposal::Draw(d)
        if q.state().opponents(asker.controller).any(|o| o == d.player) && !crate::history::first_draw_in_own_draw_step(q, d.player))
}

/// "If an opponent would mill one or more cards" (CR 701.17a, 614.1a): a mill of at least one card by an opponent of the
/// effect's controller, judged once for the whole instruction before any card moves. Bruvac the Grandiloquent and The Water
/// Crystal print it.
pub fn an_opponent_would_mill(q: &dyn Query, asker: &Asker, proposal: &Proposal) -> bool {
    matches!(proposal, Proposal::Mill(m) if m.count >= 1 && q.state().opponents(asker.controller).any(|o| o == m.player))
}

/// "If you would draw a card except the first one you draw in each of your draw steps" (CR 121.6, 614.1a): each draw on its own,
/// judged as it is about to be made, so the turn's first card drawn in the draw step is left alone, and the one after it is not.
fn you_would_draw_except_first_in_draw_step(q: &dyn Query, asker: &Asker, proposal: &Proposal) -> bool {
    you_would_draw_a_card(q, asker, proposal) && !crate::history::first_draw_in_own_draw_step(q, asker.controller)
}

/// "If you would draw a card except the first one you draw in each of your draw steps, draw two cards instead." Alhammarret's
/// Archive and Bard, King of Dale print it (and Teferi's Ageless Insight).
pub const DRAW_TWO_INSTEAD_EXCEPT_THE_FIRST_IN_YOUR_DRAW_STEP: ReplacementDef =
    replacement(ReplacementKind::Draw, you_would_draw_except_first_in_draw_step, instead_of_drawing, "draws two cards instead").draws(2);

/// "If you would draw a card while your library has no cards in it, you win the game instead" (CR 614.1a, 121.6). Each draw
/// of an instruction to draw several is asked about on its own. The win (`ReplacementDef::wins`) does nothing where a player
/// can't win or an opponent can't lose (Platinum Angel), and the draw is still replaced, so nobody loses for it either (CR
/// 104.2b, Laboratory Maniac's ruling). Laboratory Maniac and Jace, Wielder of Mysteries print it.
pub const WIN_INSTEAD_OF_DRAWING_FROM_AN_EMPTY_LIBRARY: ReplacementDef =
    replacement(ReplacementKind::Draw, you_would_draw_from_nothing, instead_of_drawing, "wins the game instead of drawing from an empty library")
        .wins();

/// "If you would gain life, you gain twice that much life instead." Each applies once to each gain, so two make four
/// times as much (Boon Reflection's ruling); a life total set higher is a gain of the difference (CR 119.5), doubled.
/// Boon Reflection, Rhox Faithmender, Alhammarret's Archive and The Wind Crystal print it.
pub const GAIN_TWICE_THAT_MUCH_LIFE: ReplacementDef =
    replacement(ReplacementKind::LifeChange, you_would_gain_life, twice_that_much_life, "you gain twice that much life");

/// "If you would gain life, you gain that much life plus 1 instead." Once to each life gain event, however much it is
/// (Angel of Vitality's ruling); a second such effect adds another. Angel of Vitality, Leyline of Hope, Heron of Hope
/// and Honor Troll print it.
pub const GAIN_THAT_MUCH_LIFE_PLUS_ONE: ReplacementDef =
    replacement(ReplacementKind::LifeChange, you_would_gain_life, that_much_life_plus_one, "you gain that much life plus 1");

/// "If an opponent would gain life": a gain by a player other than the effect's controller who is their opponent.
fn opponent_would_gain_life(q: &dyn Query, asker: &Asker, proposal: &Proposal) -> bool {
    matches!(proposal, Proposal::LifeChange(l)
        if l.amount > 0 && q.state().opponents(asker.controller).any(|p| p == l.player))
}

/// "... that player loses that much life instead", of a life gain (CR 119.3, 614.1a): the gain becomes a loss as large. The `apply` of
/// `OPPONENTS_LOSE_LIFE_INSTEAD_OF_GAINING` and of Rain of Gore, which differ only in the gains they replace.
pub fn loses_that_much_life(_: &dyn Query, _: &Asker, proposal: &mut Proposal) {
    if let Proposal::LifeChange(l) = proposal {
        l.amount = -l.amount;
    }
}

/// "If an opponent would gain life, that player loses that much life instead." The gain becomes a loss, which the
/// effects on losing life then meet (CR 616.1f), and no effect on gaining life applies to it any more (Tainted Remedy's
/// ruling). Tainted Remedy and Plague Drone print it.
pub const OPPONENTS_LOSE_LIFE_INSTEAD_OF_GAINING: ReplacementDef =
    replacement(ReplacementKind::LifeChange, opponent_would_gain_life, loses_that_much_life, "you lose that much life instead");

/// "Damage that would reduce your life total to less than N reduces it to N instead" (CR 120.4c, 614.1a): whether it
/// replaces this event - the life loss damage dealt to the effect's controller causes (`LifeChange::damage`, CR 120.3a),
/// judged with that player's other life results of the same damage event (`LifeChange::net`): at 2 life, losing 5 and
/// gaining 5 in the event reduces the total to nothing less than 1, and the effect does not apply (CR 120.4's Worship and
/// Awe Strike example). A loss that is no damage's result - an effect's, a cost's - is not about damage (the rulings), and a
/// player who already has less than N is dealt damage as normal (Fortune Thief's, Sustaining Spirit's and Elderscale Wurm's
/// rulings). A card with a condition ("if you control a creature", Worship; "as long as you have 7 or more life", Elderscale
/// Wurm; "until end of turn", Angel's Grace) asks it first, then this. Ali from Cairo, Angel of Grace, Fortune Thief, Sustaining
/// Spirit, Worship, Angel's Grace and Serra the Benevolent's emblem print it at 1, Elderscale Wurm at 7.
pub fn damage_would_reduce_your_life_below<const N: i32>(q: &dyn Query, asker: &Asker, proposal: &Proposal) -> bool {
    let Proposal::LifeChange(l) = proposal else { return false };
    let life = i64::from(q.state().player(l.player).life);
    l.player == asker.controller && l.damage && l.amount < 0 && life >= i64::from(N) && life + l.net() < i64::from(N)
}

/// "... reduces it to N instead": the damage's loss becomes the one that leaves the life total at N with the event's other
/// results - never more than it was, and never a gain. The damage itself is still dealt: it is not prevented, and lifelink
/// and "whenever you're dealt damage" see all of it (the rulings); only the life it costs changes.
pub fn reduces_your_life_to<const N: i32>(q: &dyn Query, _: &Asker, proposal: &mut Proposal) {
    if let Proposal::LifeChange(l) = proposal {
        let life = i64::from(q.state().player(l.player).life);
        let loss = i64::from(N) - life - l.alongside;
        // Between the loss as it was (below zero, `damage_would_reduce_your_life_below`) and none: within an i32.
        l.amount = loss.max(i64::from(l.amount)).min(0) as i32;
    }
}

/// [`damage_would_reduce_your_life_below`] at 1 with no other condition: Ali from Cairo, Fortune Thief and Sustaining Spirit.
pub const DAMAGE_CANT_REDUCE_YOUR_LIFE_BELOW_1: ReplacementDef = replacement(
    ReplacementKind::LifeChange,
    damage_would_reduce_your_life_below::<1>,
    reduces_your_life_to::<1>,
    "damage reduces your life total to 1 instead",
);

/// `damage_would_reduce_your_life_below::<1>` while the effect's controller controls a creature permanent (CR 109.2).
fn damage_below_1_while_you_control_a_creature(q: &dyn Query, asker: &Asker, proposal: &Proposal) -> bool {
    damage_would_reduce_your_life_below::<1>(q, asker, proposal)
        && q.permanents_of(asker.controller).into_iter().any(|p| q.chars(p).is(CardType::Creature))
}

/// "If you control a creature, damage that would reduce your life total to less than 1 reduces it to 1 instead." (CR 614.1a, 120.3a):
/// the life loss of damage that would take you below 1 is replaced while you control a creature permanent. Worship and Serra the
/// Benevolent's emblem print it.
pub const DAMAGE_LEAVES_YOU_AT_1_WHILE_YOU_CONTROL_A_CREATURE: ReplacementDef = replacement(
    ReplacementKind::LifeChange,
    damage_below_1_while_you_control_a_creature,
    reduces_your_life_to::<1>,
    "damage reduces your life total to 1 instead",
);

/// "All damage that would be dealt to you and other permanents you control is dealt to this creature instead" (CR 614.1a,
/// 120.3): whether it replaces this damage - to its controller, or to a permanent its controller controls other than
/// itself, from any source. The damage is then dealt to it by the same source, and the effects not yet applied are judged
/// against it (CR 614.6, 616.1f): a second such creature redirects it once more, and protection of the creature prevents
/// it. Ancient Adamantoise and Palisade Giant print it.
fn damage_to_you_and_your_other_permanents(q: &dyn Query, asker: &Asker, proposal: &Proposal) -> bool {
    let Proposal::Damage(d) = proposal else { return false };
    d.amount > 0 && d.target != Target::Object(asker.source) && crate::redirection::to_you_or_a_permanent_you_control(q, asker, d)
}

/// "All damage that would be dealt to you" (CR 614.1a, 120.3): damage above zero to the ability's controller, from any source, combat or
/// not. Empyrial Archangel and With Great Power redirect it.
pub fn damage_to_you(_: &dyn Query, asker: &Asker, proposal: &Proposal) -> bool {
    matches!(proposal, Proposal::Damage(d) if d.amount > 0 && d.target == Target::Player(asker.controller))
}

/// "... is dealt to this creature instead."
pub fn dealt_to_this_creature_instead(_: &dyn Query, asker: &Asker, proposal: &mut Proposal) {
    if let Proposal::Damage(d) = proposal {
        d.target = Target::Object(asker.source);
    }
}

/// "... is dealt to enchanted creature instead" (CR 614.9), or "to equipped creature": the same source deals the same damage to the
/// creature the source of this static ability is attached to, and the effects not yet applied are judged against it (CR 616.1f);
/// attached to nothing, it leaves the damage alone. Pariah, Pariah's Shield and With Great Power print it.
pub fn dealt_to_the_attached_creature_instead(q: &dyn Query, asker: &Asker, proposal: &mut Proposal) {
    if let (Proposal::Damage(d), Some(creature)) = (proposal, q.state().obj(asker.source).attached_to) {
        d.target = Target::Object(creature);
    }
}

/// "As long as this creature is untapped, ... damage that would be dealt to you by unblocked creatures" (CR 509.1h, 604.1): damage of
/// any kind, combat or not. Veteran Bodyguard prints it; Weathered Bodyguards' is combat damage only.
pub fn damage_to_you_by_an_unblocked_creature_while_this_is_untapped(q: &dyn Query, asker: &Asker, proposal: &Proposal) -> bool {
    matches!(proposal, Proposal::Damage(d) if d.target == Target::Player(asker.controller) && crate::combat::is_unblocked(q, d.source))
        && !q.state().obj(asker.source).tapped
}

/// "... that damage [is] dealt to you instead" (CR 614.9): a lasting replacement effect a spell or ability made redirects the
/// damage it replaces to its controller, the player its "you" means (CR 109.5). Blood of the Martyr ("you may have that
/// damage dealt to you instead") and Jade Monolith ("that source deals that damage to you instead").
pub fn damage_dealt_to_you_instead(_: &dyn Query, asker: &Asker, _: ObjectId, proposal: &mut Proposal) {
    if let Proposal::Damage(d) = proposal {
        d.target = Target::Player(asker.controller);
    }
}

/// "... is dealt to its controller instead", or "to that source's controller" (CR 614.9): the same damage, dealt to the player who
/// controls its source as it would be dealt - for a source that has left, who last controlled it (CR 608.2h). Harsh Judgment,
/// Mirror Strike, Reflect Damage and Reverberation print it.
pub fn dealt_to_its_sources_controller_instead(q: &dyn Query, _: &Asker, _: ObjectId, proposal: &mut Proposal) {
    if let Proposal::Damage(d) = proposal {
        d.target = Target::Player(q.controller(d.source));
    }
}

/// "... that damage is dealt to target creature instead" (CR 614.9): the same damage, dealt to the creature the lasting effect names
/// (`Query::redirected_to`, `EffectKind::Replacement`'s `into`). Its legality as a target is not checked again; where it has left the
/// battlefield or is no longer a creature or planeswalker, the core leaves the damage where it was and the effect waiting (CR 614.9,
/// 609.7b). Soltari Guerrillas prints it, and so do the redirections of `redirection`, whose recipient may also be a player.
pub fn dealt_to_the_named_creature_instead(q: &dyn Query, _: &Asker, _: ObjectId, proposal: &mut Proposal) {
    if let Proposal::Damage(d) = proposal {
        d.target = q.redirected_to();
    }
}

/// "The next time a source of your choice would deal damage to [whom the effect names] this turn" (CR 609.7a): a lasting
/// replacement effect made about the source chosen, which applies to damage that source deals (`prevention::by_chosen_source`);
/// the core asks it only about damage to the recipient it names (`EffectKind::Replacement`'s `to`, CR 614.1a). Jade Monolith
/// ("to target creature") and Nova Pentacle ("to you").
pub fn damage_from_chosen_source(q: &dyn Query, _: &Asker, chosen: ObjectId, proposal: &Proposal) -> bool {
    matches!(proposal, Proposal::Damage(d) if crate::prevention::by_chosen_source(q, chosen, d))
}

/// See [`damage_to_you_and_your_other_permanents`].
pub const DAMAGE_TO_YOU_AND_YOUR_OTHER_PERMANENTS_IS_DEALT_TO_THIS: ReplacementDef = replacement(
    ReplacementKind::Damage,
    damage_to_you_and_your_other_permanents,
    dealt_to_this_creature_instead,
    "the damage is dealt to this creature instead",
);

/// "If a source you control would deal noncombat damage to an opponent or a permanent an opponent controls" (CR 614.1,
/// 120.3): damage of any source its controller controls (a spell or an ability on the stack, a permanent), of an amount
/// above zero (damage already prevented to nothing is no damage to add to, CR 615.6) that is not combat damage, dealt to
/// an opponent of the controller or a permanent an opponent controls. Aether Revolt (under revolt) and Artist's Talent (at
/// level 3), each with `plus::<2>`, and Tomik, Izzet Sparkmage (with `plus::<1>`) print it.
pub fn noncombat_damage_you_deal_to_an_opponent_or_their_permanent(q: &dyn Query, asker: &Asker, proposal: &Proposal) -> bool {
    matches!(proposal, Proposal::Damage(d) if !d.combat) && damage_you_deal_to_an_opponent_or_their_permanent(q, asker, proposal)
}

/// "If a source you control would deal damage to an opponent or a permanent an opponent controls" (CR 614.1, 120.3): damage of
/// any source its controller controls, combat or not, of an amount above zero (CR 615.6), dealt to an opponent of the
/// controller or a permanent an opponent controls. Fated Firepower prints it, and the noncombat form above narrows it.
pub fn damage_you_deal_to_an_opponent_or_their_permanent(q: &dyn Query, asker: &Asker, proposal: &Proposal) -> bool {
    let Proposal::Damage(d) = proposal else { return false };
    d.amount > 0
        && q.controller(d.source) == asker.controller
        && match d.target {
            Target::Player(player) => q.state().opponents(asker.controller).any(|opponent| opponent == player),
            recipient => recipient.object().is_some_and(|id| q.controller(id) != asker.controller),
        }
}

/// "... it deals that much damage plus `N` instead" (CR 614.1): the damage about to be dealt is `N` greater.
pub fn plus<const N: u32>(_: &dyn Query, _: &Asker, proposal: &mut Proposal) {
    if let Proposal::Damage(d) = proposal {
        d.amount = d.amount + N;
    }
}

/// "... it deals that much damage minus `N` instead" (CR 614.1a): `N` less, and none is dealt where that leaves nothing. Lashknife
/// Barrier and Benevolent Unicorn print it.
pub fn minus<const N: u32>(_: &dyn Query, _: &Asker, proposal: &mut Proposal) {
    if let Proposal::Damage(d) = proposal {
        d.amount = d.amount.saturating_sub(N);
    }
}

/// "... it deals double that damage instead" / "... twice that much damage instead" (CR 614.1a, 120.3): the damage about to be
/// dealt is twice as much, still dealt by the same source to the same recipient (the rulings), once it has been divided or
/// assigned among its recipients. Two such effects make it four times as much (CR 614.5), and the player or controller of the
/// permanent it is dealt to orders it with other replacement and prevention effects (CR 616.1). Furnace of Rath, Gisela, Blade
/// of Goldnight, Trance Kuja, Collective Inferno, Mjölnir, Hammer of Thor, Neriv, Heart of the Storm and Lightning, Army of One
/// print it.
pub fn double_that_damage(_: &dyn Query, _: &Asker, proposal: &mut Proposal) {
    if let Proposal::Damage(d) = proposal {
        d.amount = d.amount * 2;
    }
}

/// "Damage can't be prevented this turn. If a source you control would deal damage this turn ..., it deals [more] instead" (CR 615.12,
/// 614.1a): no damage can be prevented this turn, and the card's first granted replacement is made for this turn by the spell, in that
/// order (CR 608.2c); both last until the turn ends (CR 611.2a), whatever becomes a source its controller controls before then. Insult
/// and Isengard Unleashed print it.
pub fn damage_cant_be_prevented_and_is_replaced_this_turn(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.damage_cant_be_prevented();
    g.end_sentence();
    make_replacement_this_turn(g, item)
}

/// "If ... would deal damage ..., [do something] instead" (CR 614.1a, 614.6): the damage is not dealt, so there is no lifelink and no
/// damage trigger. It is replaced, not prevented, so damage that can't be prevented is replaced all the same (CR 615.12). What is
/// done instead is the replacement's `then`. Soul-Scar Mage and Force Bubble (counters instead) and Crumbling
/// Sanctuary (exiled cards instead) print it.
pub fn damage_is_not_dealt(_: &dyn Query, _: &Asker, proposal: &mut Proposal) {
    if let Proposal::Damage(d) = proposal {
        d.amount = 0;
    }
}

/// "... instead that player mills that many cards" (CR 614.1a, 701.17a): the `then` of a replacement of damage to a player whose
/// `apply` is `damage_is_not_dealt`. Szadek, Lord of Secrets and Undead Alchemist print it.
pub fn that_player_mills_instead(_: &mut dyn Game, _: &Asker, damage: &[Replaced]) -> Vec<Together> {
    damage
        .iter()
        .filter_map(|r| {
            let Proposal::Damage(d) = r.before else { return None };
            Some(Together::Mill { player: d.target.player()?, count: d.amount })
        })
        .collect()
}

/// "If a source would deal damage to a permanent or player" (CR 614.1a, 120.3): any source's damage, combat or not, to anything, once
/// it is divided among its recipients (the rulings). Furnace of Rath, Dictate of the Twin Gods and Ghosts of the Innocent print it.
pub fn source_would_deal_damage(_: &dyn Query, _: &Asker, proposal: &Proposal) -> bool {
    matches!(proposal, Proposal::Damage(_))
}

/// "If a spell would deal damage" (CR 112.1, 614.1a, 609.7): the source is on the stack as a spell - not a card in another zone, nor the
/// source of an ability, nor a creature a spell tells to deal the damage. Benevolent Unicorn, Fire Servant and Harsh Judgment print it.
pub fn a_spell_would_deal_damage(q: &dyn Query, _: &Asker, proposal: &Proposal) -> bool {
    matches!(proposal, Proposal::Damage(d) if q.state().obj(d.source).zone.is(ZoneKind::Stack))
}

/// "If a source you control would deal damage to a permanent or player" (CR 614.1a, 120.3): any source its controller controls, combat or
/// not, to anything, once the damage is divided or assigned among its recipients (the rulings). City on Fire, Fiery Emancipation
/// and Angrath's Marauders print it.
pub fn source_you_control_would_deal_damage(q: &dyn Query, asker: &Asker, proposal: &Proposal) -> bool {
    matches!(proposal, Proposal::Damage(d) if q.controller(d.source) == asker.controller)
}

/// "If a source would deal damage to an opponent or a permanent an opponent controls" (CR 614.1a, 120.3): any source's damage, an
/// opponent's own included (the rulings), once it is divided or assigned among its recipients. Damage already prevented to nothing is
/// no damage (CR 615.6). Gisela, Blade of Goldnight prints it, and Rem Karolus, Stalwart Slayer of a spell.
pub fn damage_to_an_opponent_or_their_permanent(q: &dyn Query, asker: &Asker, proposal: &Proposal) -> bool {
    let Proposal::Damage(d) = proposal else { return false };
    let dealt_to = d.target.player().or_else(|| d.target.object().map(|id| q.controller(id)));
    d.amount > 0 && dealt_to.is_some_and(|player| q.state().opponents(asker.controller).any(|opponent| opponent == player))
}

/// "If another red source you control would deal damage to a permanent or player" (CR 614.1a, 609.7): a red source of any kind, combat
/// damage or not, but not the permanent itself. Damage prevented to nothing is no damage to add to (CR 615.6). Jaya, Venerated
/// Firemage and Embermaw Hellion print it.
pub fn another_red_source_you_control_would_deal_damage(q: &dyn Query, asker: &Asker, proposal: &Proposal) -> bool {
    source_you_control_would_deal_damage(q, asker, proposal)
        && matches!(proposal, Proposal::Damage(d) if d.amount > 0
            && d.source != asker.source
            && q.damage_source_chars(d.source).colors.has(q.words(asker.source).color(Color::Red)))
}

/// "If a creature you control would deal damage to a permanent or player" (CR 614.1a, 120.3): as `source_you_control_would_deal_damage`,
/// from a creature as it is when the damage would be dealt, or as it last was if it has left (CR 608.2h), so a spell or a noncreature
/// permanent is not one. Gratuitous Violence prints it, and Uncivil Unrest of one with a +1/+1 counter on it.
pub fn creature_you_control_would_deal_damage(q: &dyn Query, asker: &Asker, proposal: &Proposal) -> bool {
    source_you_control_would_deal_damage(q, asker, proposal) && matches!(proposal, Proposal::Damage(d) if q.chars(d.source).is(CardType::Creature))
}

/// "If this creature would deal combat damage to a player" (CR 510.2, 614.1a): Charging Tuskodon and Szadek, Lord of Secrets print it.
pub fn this_would_deal_combat_damage_to_a_player(_: &dyn Query, asker: &Asker, proposal: &Proposal) -> bool {
    matches!(proposal, Proposal::Damage(d) if d.combat && d.source == asker.source && d.target.player().is_some())
}

/// "... it deals `N` damage to [it] instead" (CR 614.1a): `N`, whatever it would have dealt. Divine Presence (3), Forethought Amulet
/// (2) and Equal Treatment (2) print it.
pub fn it_deals_this_much_damage_instead<const N: u32>(_: &dyn Query, _: &Asker, proposal: &mut Proposal) {
    if let Proposal::Damage(d) = proposal {
        d.amount = N;
    }
}

/// "... it deals triple that damage instead." (CR 614.1a): the damage about to be dealt is three times as much. Each such effect
/// applies once (CR 614.5), so two make nine times the damage.
pub fn triple_that_damage(_: &dyn Query, _: &Asker, proposal: &mut Proposal) {
    if let Proposal::Damage(d) = proposal {
        d.amount = d.amount * 3;
    }
}

/// "The next time [this creature] would deal combat damage this turn" (CR 510.2, 614.1a): a lasting replacement effect made about
/// that creature applies to the combat damage it deals, whomever it is dealt to; the card makes it `.once()`. Goblin Psychopath
/// and Impulsive Maneuvers print it.
pub fn combat_damage_dealt_by_it(_: &dyn Query, _: &Asker, creature: ObjectId, proposal: &Proposal) -> bool {
    matches!(proposal, Proposal::Damage(d) if d.combat && d.source == creature)
}

/// [`double_that_damage`] for a lasting replacement effect a spell or ability made. Desperate Gambit, Impulsive Maneuvers and
/// Blind Fury print "it deals double that damage instead".
pub fn it_deals_double_that_damage(q: &dyn Query, asker: &Asker, _: ObjectId, proposal: &mut Proposal) {
    double_that_damage(q, asker, proposal);
}

/// "If a source you control would deal damage this turn" (CR 614.1a, 120.3): a lasting replacement effect a spell or ability made
/// applies to damage from any source its controller controls as it would be dealt, combat damage or not, to a permanent or a player.
/// Insult // Injury and Quest for Pure Flame print it, with `it_deals_double_that_damage`.
pub fn damage_from_a_source_you_control(q: &dyn Query, asker: &Asker, _: ObjectId, proposal: &Proposal) -> bool {
    matches!(proposal, Proposal::Damage(d) if q.controller(d.source) == asker.controller)
}

/// "... reveal it and shuffle it into its owner's library instead."
fn reveal_and_shuffle_into_library(q: &dyn Query, _: &Asker, proposal: &mut Proposal) {
    if let Proposal::ZoneChange(z) = proposal {
        // A card only ever goes to its owner's graveyard (CR 400.3), so that player's library is its owner's.
        z.to = Zone::library(q.obj(z.object).owner);
        z.reveal = true;
        z.shuffle = true;
    }
}

/// "If [this card] would be put into a graveyard from anywhere, reveal [this card] and shuffle it into its owner's library
/// instead." Blightsteel Colossus and Progenitus print it.
pub const REVEAL_AND_SHUFFLE_INTO_LIBRARY_INSTEAD_OF_GRAVEYARD: ReplacementDef =
    replacement(ReplacementKind::ZoneChange, this_would_be_put_into_a_graveyard, reveal_and_shuffle_into_library, "shuffles it into its owner's library")
        .own_everywhere();

/// "If [this card] would be put into a graveyard from anywhere, exile it instead." The back face of a card with disturb
/// (CR 702.146) prints it: Gutter Shortcut, Distracting Geist's Clever Distraction and Hook-Haunt Drifter among them. It is
/// an ability of that face alone, so it works only while that face is up - on the stack, where a countered spell or an Aura
/// with no legal target is exiled, and on the battlefield (CR 712.6b, 712.6d) - and a card discarded or milled, its front face up
/// (CR 712.6a), goes to the graveyard.
pub const EXILE_INSTEAD_OF_GRAVEYARD: ReplacementDef =
    replacement(ReplacementKind::ZoneChange, this_would_be_put_into_a_graveyard, exile_instead_apply, "exiles it").own_everywhere();

/// "Lands you control enter untapped." (CR 614.1d), as Spelunking and The Wandering Minstrel print it: every land entering the
/// battlefield under the asker's control, judged as it would exist there (CR 614.12), whether it would enter tapped as the event
/// stands or not. So a land whose own "enters tapped" also applies has its controller order the two (CR 616.1): its own first,
/// then this, and it enters untapped; this first, then its own, and it enters tapped (the rulings).
fn lands_you_control_enter_applies(q: &dyn Query, asker: &Asker, proposal: &Proposal) -> bool {
    let Proposal::ZoneChange(z) = proposal else { return false };
    z.to.is(ZoneKind::Battlefield) && z.controller == asker.controller && q.chars(z.object).is(CardType::Land)
}

/// The apply half of [`LANDS_YOU_CONTROL_ENTER_UNTAPPED`]: the land enters untapped.
fn lands_enter_untapped(_: &dyn Query, _: &Asker, proposal: &mut Proposal) {
    if let Proposal::ZoneChange(z) = proposal {
        z.tapped = false;
    }
}

/// "Lands you control enter untapped." (CR 614.1d): the whole replacement, as Spelunking and The Wandering Minstrel print it.
pub const LANDS_YOU_CONTROL_ENTER_UNTAPPED: ReplacementDef =
    replacement(ReplacementKind::ZoneChange, lands_you_control_enter_applies, lands_enter_untapped, "lands you control enter untapped");

/// A count of what a replacement adds a +1/+1 counter for, as the card's own ability reads it (CR 614.1c, 205.3m): read as
/// the permanent would enter, so the object entering is not counted yet (CR 614.12).
pub type AlreadyControlled = fn(&dyn Query, &Asker) -> i32;

/// "Each [subtype] you control enters with an additional +1/+1 counter on it for each [already]" (CR 614.1c, 614.12, 122.6):
/// a permanent about to enter the battlefield under this ability's controller that is one of `subtype` as it would exist
/// there (CR 614.12), card or token alike, with at least one counter for `already` to add. A permanent entering at the same
/// time as another is not on the battlefield yet, so it counts neither for that one nor for itself. Giada, Font of Hope and
/// Jean-Luc, Mon Capitaine print it.
pub fn a_subtype_you_control_enters_with_a_counter_for_each(
    q: &dyn Query,
    asker: &Asker,
    proposal: &Proposal,
    subtype: Subtype,
    already: AlreadyControlled,
) -> bool {
    matches!(proposal, Proposal::ZoneChange(z)
        if z.to.is(ZoneKind::Battlefield)
            && z.controller == asker.controller
            && q.chars(z.object).has_subtype(subtype))
        && already(q, asker) > 0
}

/// The other half of `a_subtype_you_control_enters_with_a_counter_for_each`: that many +1/+1 counters, all at once, as part
/// of how the permanent enters (CR 614.1c, 122.6).
pub fn add_a_counter_for_each(q: &dyn Query, asker: &Asker, proposal: &mut Proposal, already: AlreadyControlled) {
    let more = already(q, asker);
    if let Proposal::ZoneChange(z) = proposal {
        z.counters[CounterKind::PlusOne as usize] += more;
    }
}

/// "If a creature you control would explore" (CR 614.1a, 701.44): the creature, even one that has left the battlefield by the time
/// it explores (CR 701.44c), under the controller it had. A permanent that is not a creature as it explores still explores (the
/// rulings), but it is not a creature you control, so its explore is not replaced. Twists and Turns and Topography Tracker print it.
pub fn your_creature_would_explore(q: &dyn Query, asker: &Asker, proposal: &Proposal) -> bool {
    matches!(proposal, Proposal::Explore(e) if q.state().obj(e.creature).controller == asker.controller && q.chars(e.creature).is(CardType::Creature))
}

/// "... instead [something else happens and] it explores": the explore itself goes on as it was, and what is added to it is the
/// replacement's `then` (CR 614.6). Twists and Turns scries first, Topography Tracker explores once more.
pub fn the_explore_goes_on(_: &dyn Query, _: &Asker, _: &mut Proposal) {}

/// Mana output by the basic land types named in a single replacement effect (CR 106.12b, 614.5).
/// Naked Singularity and Reality Twist let the tapping player choose among all matching types; every mana has that type.
pub fn land_type_mana(q: &dyn Query, asker: &Asker, permanent: ObjectId, mapping: &[(Subtype, Mana)]) -> Vec<Mana> {
    let chars = q.chars(permanent);
    let words = q.words(asker.source);
    let mut result = Vec::new();
    for &(land_type, mana) in mapping {
        if chars.has_subtype(words.subtype(land_type)) {
            result.push(mana);
        }
    }
    result
}
