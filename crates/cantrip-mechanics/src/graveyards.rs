//! "A card in a graveyard", any graveyard (CR 404.1): every player's graveyard is read, in seat order and each in the order
//! the zone keeps it (the order its cards arrived, the top last).

use cantrip_api::*;

/// Every card in every player's graveyard: Breaking // Entering's "a creature card from a graveyard", Superior Spider-Man's "any
/// creature card in a graveyard", Echoing Deeps's "a land card in a graveyard" and Necrotic Ooze's "creature cards in all
/// graveyards". The caller narrows them by card type.
pub fn cards_in_graveyards(s: &GameState) -> impl Iterator<Item = ObjectId> + '_ {
    s.seats().flat_map(|p| s.graveyard_cards(p))
}

/// "Exile a card from a graveyard" (CR 608.2d, 406.2) as an ability's whole effect, for a card whose other ability reads
/// "the exiled card": the controller chooses it from any graveyard, not targeted, and it is exiled with the source, linked
/// to this ability (CR 607.2a, `Game::linked`), so the linked ability finds this object's card and no other's. With no card
/// in any graveyard nothing is chosen. Cemetery Illuminator, Cemetery Gatekeeper and Cemetery Prowler print it.
pub fn exile_a_card_from_a_graveyard_with_this(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let cards: Vec<ObjectId> = cards_in_graveyards(g.state()).collect();
    let rule = crate::select::cards(crate::select::exactly(1));
    let Some(&card) = crate::choose::select(g, item.controller, item.object, Purpose::Exile, cards, rule)?.first() else {
        return Ok(());
    };
    g.exile_with(&[card], g.linked(item), false);
    Ok(())
}

/// "If this card is in your graveyard" (CR 603.4, 400.7), the condition of an ability that functions there: its source is still the
/// card it was, in the graveyard of the ability's controller. Master of Death prints it, and Genesis in its older wording, "if this
/// creature is in your graveyard".
pub fn this_card_is_in_your_graveyard(q: &dyn Query, asker: &Asker) -> bool {
    let obj = q.obj(asker.source);
    obj.became.is_none() && obj.zone == Zone::graveyard(asker.controller)
}

/// "As this enters, exile [`count`] creature cards from your graveyard" (CR 614.1c, 614.12): a replacement effect, so the choice
/// is made before the permanent is on the battlefield and nobody can respond to it. The cards are linked to the permanent
/// `entering` becomes (CR 607.2b), for its other ability to find, and returned as they are in exile. Mimeoplasm, Revered One (up to X)
/// and Sutured Ghoul (any number) print it.
pub fn as_this_enters_exile_creature_cards(g: &mut dyn Game, entering: &Entering, count: Count) -> Result<Vec<ObjectId>, Suspend> {
    let asker = g.enters_asker(entering, entering.controller);
    let cards = g.state().zone(Zone::graveyard(entering.controller)).iter().rev().copied()
        .filter(|&id| crate::targets::card_in_your_graveyard(g, &asker, Target::Object(id), &[]))
        .collect();
    let rule = crate::select::creature_cards(count);
    let selected = crate::choose::select(g, entering.controller, entering.object, Purpose::Exile, cards, rule)?;
    Ok(g.exile_with(&selected, g.enters_linked(entering), false))
}

/// "If this card is in a graveyard, effects from spells named Muscle Burst count it as a card named Muscle Burst": a static ability of
/// the card in the graveyard (CR 113.6b, 604.1). It changes no characteristic, the name included, so it has no effect of its own in
/// the layers: the effect that counts asks for it (`cards_counted_as_named`). Diligent Farmhand prints it, and Pardic Firecat of Flame
/// Burst.
pub const COUNTED_AS_MUSCLE_BURST: StaticDef = StaticDef {
    text: "If this card is in a graveyard, effects from spells named Muscle Burst count it as a card named Muscle Burst.",
    from: ZoneKind::Graveyard,
    ..StaticDef::BLANK
};

/// "The number of cards named [`name`] in all graveyards" as counted by an effect of a spell of that name: the cards that have the name
/// (CR 201.2), and those with the ability `counted_as` there, unless they have lost it (Yixlid Jailer, CR 613.1f). Muscle Burst counts
/// so, and Flame Burst does with an ability of its own.
pub fn cards_counted_as_named(q: &dyn Query, name: &str, counted_as: &StaticDef) -> usize {
    let has_the_ability = |id: ObjectId| q.card(q.chars(id).card).statics.iter().any(|own| own.text == counted_as.text) && !q.lost_all_abilities(id);
    cards_in_graveyards(q.state()).filter(|&id| crate::library::object_names(q, id).contains(&name) || has_the_ability(id)).count()
}

/// Every creature card in every graveyard (CR 404.1), by the characteristics it has there now: Lhurgoyf's and Cruel
/// Somnophage's "the number of creature cards in all graveyards" (as `creature_cards_in_graveyards_in_layers`), Rise of the Dark
/// Realms' "all creature cards from all graveyards" and Superior Spider-Man's "any creature card in a graveyard".
pub fn creature_cards_in_graveyards(q: &dyn Query) -> impl Iterator<Item = ObjectId> + '_ {
    creature_cards(q.state(), move |id| q.chars(id))
}

/// `creature_cards_in_graveyards` during a continuous effect, by the characteristics of the preceding layers: a
/// characteristic-defining ability's count (CR 604.3), Lhurgoyf's and Cruel Somnophage's.
pub fn creature_cards_in_graveyards_in_layers(q: &dyn LayerQuery) -> impl Iterator<Item = ObjectId> + '_ {
    creature_cards(q.state(), move |id| q.chars(id))
}

/// "Each player puts a creature card [`allowed`] from their graveyard onto the battlefield" (CR 101.4, 110.2a): each in turn
/// order chooses one from their own graveyard, which is not a target; one with no such card there chooses nothing. Then the
/// cards chosen enter all at once, each under its chooser's control. Exhume (any creature card) and Crypt Champion ("with mana
/// value 3 or less") print it.
pub fn each_player_puts_a_creature_card_onto_the_battlefield(g: &mut dyn Game, source: ObjectId, allowed: fn(&dyn Query, ObjectId) -> bool) -> Result<(), Suspend> {
    let mut entering = Vec::new();
    let players: Vec<PlayerId> = g.state().apnap().collect();
    crate::players::each_in_turn(g, &players, |g, player| {
        let graveyard: Vec<ObjectId> = g.state().graveyard_cards(player).collect();
        let eligible: Vec<ObjectId> = graveyard.iter().copied().filter(|&c| g.chars(c).is(CardType::Creature) && allowed(g, c)).collect();
        if !eligible.is_empty() {
            let rule = Selection::listed(Count::Exactly(1), &graveyard, eligible).called("creature card");
            let chosen = crate::choose::select(g, player, source, Purpose::PutOntoBattlefield, graveyard, rule)?;
            entering.extend(chosen.into_iter().map(|card| (card, player, false, player)));
        }
        Ok(())
    })?;
    g.put_all_onto_battlefield_by(&entering, &[])?;
    Ok(())
}

fn creature_cards<'a>(s: &'a GameState, chars: impl Fn(ObjectId) -> Chars + 'a) -> impl Iterator<Item = ObjectId> + 'a {
    cards_in_graveyards(s).filter(move |&card| chars(card).is(CardType::Creature))
}

/// "The top creature card of your graveyard": a graveyard is kept in order, its last card the top one (CR 404.2), and cards put
/// into it together are in the order their owner chose (CR 404.3), so there is nothing to choose or target. Shallow Grave, Corpse
/// Dance, Zombie Scavengers, Barrow Ghoul and Circling Vultures print it; each declares `CardDef::reads_graveyard_order`.
pub fn top_creature_card(q: &dyn Query, player: PlayerId) -> Option<ObjectId> {
    q.state().graveyard_cards(player).filter(|&card| q.chars(card).is(CardType::Creature)).last()
}

/// `top_creature_card` as what a cost may take ("exile the top creature card of your graveyard"): one card, so the payer has
/// nothing to choose. Barrow Ghoul, Circling Vultures and Zombie Scavengers print it.
pub fn is_your_top_creature_card(q: &dyn Query, asker: &Asker, card: ObjectId) -> bool {
    top_creature_card(q, asker.controller) == Some(card)
}

/// "Sacrifice this creature unless you exile the top creature card of your graveyard" (CR 118.12a, 701.13a, 701.21a): with no
/// creature card there its controller can't pay, is not asked, and sacrifices it. Barrow Ghoul and Circling Vultures print it.
pub fn sacrifice_this_unless_exile_top_creature_card(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    crate::effects::sacrifice_this_unless_pay(g, item, exile_from_graveyard_of(1, is_your_top_creature_card))
}

/// "Target player exiles all [cards] from their graveyard": every card in the target player's graveyard that `wanted` accepts,
/// exiled together. Tombfire ("all cards with flashback") and Mudhole ("all land cards") print it. The
/// player is read only while the target is still legal (CR 608.2b): with none, nothing is exiled.
pub fn target_player_exiles_all_from_graveyard(g: &mut dyn Game, item: &StackItem, wanted: impl Fn(&dyn Query, ObjectId) -> bool) -> Result<(), Suspend> {
    let Some(player) = crate::targets::player(g, item, 0) else { return Ok(()) };
    let cards: Vec<ObjectId> = g.state().graveyard_cards(player).filter(|&card| wanted(g, card)).collect();
    g.exile_all(&cards);
    Ok(())
}

/// "Put all creature cards from all graveyards onto the battlefield under your control." (CR 404.1, 110.2a, 101.4): every creature
/// card in every graveyard as this resolves, an opponent's included, enters together under your control, so each sees the others
/// enter (CR 603.6a). Rise of the Dark Realms, Liliana Vess and Sheoldred's The True Scriptures print it.
pub fn put_all_creature_cards_from_all_graveyards_onto_the_battlefield(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let cards: Vec<(ObjectId, PlayerId)> = creature_cards_in_graveyards(g).map(|card| (card, you)).collect();
    g.put_all_onto_battlefield(&cards)?;
    Ok(())
}

/// "Return all creature cards from your graveyard to the battlefield." (CR 400.7, 110.2a): every creature card in your graveyard as
/// this resolves enters together, under your control. Awakening Hall and Liliana, Death Wielder print it.
pub fn return_all_creature_cards_from_your_graveyard(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let creatures: Vec<(ObjectId, PlayerId)> =
        g.state().graveyard_cards(you).filter(|&card| g.chars(card).is(CardType::Creature)).map(|card| (card, you)).collect();
    g.put_all_onto_battlefield(&creatures)?;
    Ok(())
}

/// "Each player exiles all [type] cards from their graveyard, then sacrifices all [type]s they control, then puts all cards they
/// exiled this way onto the battlefield": three instructions in the order written (CR 608.2c), each done by every player at the
/// same time (CR 101.4). The cards put onto the battlefield are the ones the first instruction exiled: a permanent sacrificed by
/// the second stays in its owner's graveyard, or wherever a replacement sent it instead. Each card was exiled from its owner's
/// graveyard (CR 400.3), so its owner puts it onto the battlefield, under their control (CR 110.2a). Every leaves- and
/// enters-the-battlefield ability waits until the spell has finished resolving (CR 603.3). Living Death and Living End
/// (creature) and Scrap Mastery (artifact) print it.
pub fn each_player_exchanges_graveyard_and_battlefield(g: &mut dyn Game, card_type: CardType) -> Result<(), Suspend> {
    let in_graveyards: Vec<ObjectId> = cards_in_graveyards(g.state()).filter(|&id| g.chars(id).is(card_type)).collect();
    let exiled = g.exile_all(&in_graveyards);
    let permanents: Vec<(PlayerId, ObjectId)> = g
        .state()
        .apnap()
        .flat_map(|player| g.permanents_of(player).into_iter().map(move |id| (player, id)))
        .filter(|&(_, id)| g.chars(id).is(card_type))
        .collect();
    g.sacrifice_each(&permanents);
    let returning: Vec<(ObjectId, PlayerId)> = exiled.into_iter().map(|card| (card, g.obj(card).owner)).collect();
    g.put_all_onto_battlefield(&returning)?;
    Ok(())
}

/// Whether `played` shares a card type with a card exiled with the source (CR 205.2a, 607.2a). Card types only: supertypes
/// and subtypes are not among them, and a card with several types shares if any one does. Cemetery Gatekeeper and Cemetery
/// Protector print "if it shares a card type with the exiled card".
pub fn shares_a_type_with_the_exiled_card(q: &dyn Query, asker: &Asker, played: ObjectId) -> bool {
    q.exiled_with(q.linked_to(asker)).into_iter().any(|card| crate::select::objects_share_a_card_type(q, &[played, card]))
}
