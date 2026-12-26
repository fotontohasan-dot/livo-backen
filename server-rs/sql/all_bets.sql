WITH casino AS (
    SELECT pt.user_id, pt.provider, COALESCE(pt.round_id, pt.provider_tx_id) AS rk, MIN(pt.id) AS first_id, MIN(pt.created_at) AS at,
           MAX(pt.game_id) AS game_id,
           SUM(CASE WHEN NOT (pt.status NOT IN ('cancelled','rolled_back','reversed')) THEN 0 WHEN (pt.type IN ('debit','bet') AND NOT (pt.type = 'adjust'
  OR (pt.type = 'debit' AND pt.provider = 'panda_sports' AND COALESCE(pt.raw_payload->>'bizType', '1') <> '1')
  OR (pt.type = 'debit' AND pt.provider = 'db_esports' AND COALESCE(pt.raw_payload->>'type', '1') <> '1'))) THEN pt.amount WHEN (pt.type = 'credit' AND pt.provider = 'panda_sports' AND COALESCE(pt.raw_payload->>'bizType', '2') = '3') THEN -pt.amount ELSE 0 END) AS stake,
           SUM(CASE WHEN NOT (pt.status NOT IN ('cancelled','rolled_back','reversed')) THEN 0 WHEN (pt.type IN ('credit','win') AND NOT (pt.type = 'credit' AND pt.provider = 'panda_sports' AND COALESCE(pt.raw_payload->>'bizType', '2') = '3')) THEN pt.amount WHEN (pt.type = 'adjust'
  OR (pt.type = 'debit' AND pt.provider = 'panda_sports' AND COALESCE(pt.raw_payload->>'bizType', '1') <> '1')
  OR (pt.type = 'debit' AND pt.provider = 'db_esports' AND COALESCE(pt.raw_payload->>'type', '1') <> '1')) THEN -pt.amount ELSE 0 END) AS win,
           BOOL_OR((pt.type IN ('debit','bet') AND NOT (pt.type = 'adjust'
  OR (pt.type = 'debit' AND pt.provider = 'panda_sports' AND COALESCE(pt.raw_payload->>'bizType', '1') <> '1')
  OR (pt.type = 'debit' AND pt.provider = 'db_esports' AND COALESCE(pt.raw_payload->>'type', '1') <> '1')))) AS has_bet,
           BOOL_OR((pt.type IN ('credit','win') AND NOT (pt.type = 'credit' AND pt.provider = 'panda_sports' AND COALESCE(pt.raw_payload->>'bizType', '2') = '3')) AND pt.status NOT IN ('cancelled','rolled_back','reversed')) AS has_credit,
           MAX(pt.provider_tx_id) FILTER (WHERE pt.provider = 'db_live' AND pt.type = 'bet') AS live_bet,
           MAX(pt.raw_payload->>'orderStr') FILTER (WHERE pt.provider = 'panda_sports' AND pt.type = 'debit') AS order_str
      FROM provider_transactions pt
     WHERE pt.created_at >= $1::timestamptz AND pt.type IN ('debit','bet','credit','win','adjust') AND pt.provider <> 'db_esports'
     GROUP BY pt.user_id, pt.provider, COALESCE(pt.round_id, pt.provider_tx_id)
  ), rows AS (
    SELECT 'b' || b.id AS id, b.user_id, NULL::text AS provider,
           'sports' AS tab,
           COALESCE(NULLIF(TRIM(COALESCE(m.team_a, '') || ' vs ' || COALESCE(m.team_b, '')), 'vs'), m.title) AS title,
           b.runner || ' · ' || b.odd || CASE WHEN b.bet_type = 'lay' THEN ' (Lay)' ELSE '' END AS detail,
           (CASE WHEN b.bet_type = 'lay' THEN COALESCE(b.liability, 0) ELSE b.stake END)::numeric AS stake,
           (CASE WHEN b.status = 'won' THEN (CASE WHEN b.potential_payout > 0 THEN b.potential_payout
                                                   WHEN b.bet_type = 'lay' THEN b.stake + COALESCE(b.liability, 0) ELSE b.stake * b.odd END)
                 ELSE 0 END)::numeric AS win,
           CASE WHEN b.status IN ('won','lost','pending') THEN b.status ELSE 'void' END AS status,
           COALESCE(b.settled_at, b.created_at::timestamptz) AS at
      FROM bets b LEFT JOIN matches m ON m.id = b.match_id
     WHERE (b.created_at >= $1::timestamptz OR b.status = 'pending') AND COALESCE(b.is_demo, false) = false
    UNION ALL
    SELECT 'a' || a.id, a.user_id, NULL, 'sports', NULL, a.selection_count || 'x · ' || a.total_odd,
           a.stake::numeric,
           (CASE WHEN a.status = 'won' THEN a.potential_win ELSE 0 END)::numeric,
           CASE WHEN a.status IN ('won','lost','pending') THEN a.status ELSE 'void' END,
           COALESCE(a.settled_at, a.created_at)::timestamptz
      FROM accumulators a WHERE (a.created_at >= $1::timestamptz OR a.status = 'pending')
    UNION ALL
    SELECT 'c' || c.first_id, c.user_id, c.provider,
           CASE c.provider WHEN 'db_slots' THEN 'slots' WHEN 'db_live' THEN 'live'
                           WHEN 'db_esports' THEN 'sports' WHEN 'panda_sports' THEN 'sports'
                           ELSE (CASE
  WHEN g.category ~* 'live' THEN 'live'
  WHEN g.category ~* 'fish' OR g.name ~* '(fishing|ocean king|fish hunter|dinosaur tycoon|boom legend)' THEN 'fishing'
  WHEN g.category ~* '(lotter|keno|bingo|lotto)' OR g.name ~* '(lottery|keno|bingo|lotto)' THEN 'lottery'
  WHEN g.category ~* '(poker|table|card|baccarat|blackjack|roulette)'
    OR g.name ~* '(poker|baccarat|blackjack|teen ?patti|andar|rummy|dragon ?(&|and)? ?tiger|sic ?bo|roulette|callbreak|ludo|domino|jhandi)' THEN 'poker'
  ELSE 'slots' END) END,
           g.name, NULL,
           c.stake::numeric, c.win::numeric,
           CASE WHEN c.has_bet AND c.stake <= 0 AND c.win <= 0 THEN 'void'
                WHEN c.provider = 'panda_sports' AND c.has_bet AND NOT c.has_credit AND c.at > NOW() - INTERVAL '7 days'
                     AND NOT EXISTS (SELECT 1 FROM dbg_bet_records r
                                      WHERE r.provider = 'panda-sports' AND r.user_id = c.user_id AND r.is_settled
                                        AND POSITION(r.bet_id IN COALESCE(c.order_str, '')) > 0) THEN 'pending'
                WHEN c.provider = 'db_live' AND c.has_bet AND NOT c.has_credit AND c.at > NOW() - INTERVAL '1 hour'
                     AND NOT EXISTS (SELECT 1 FROM live_bet_records r
                                      WHERE r.user_id = c.user_id AND r.is_settled AND (r.round_no = c.rk OR 'bet:' || r.bet_id = c.live_bet)) THEN 'pending'
                WHEN c.win >= c.stake AND c.win > 0 THEN 'won' ELSE 'lost' END,
           c.at
      FROM casino c
      LEFT JOIN games g ON g.provider = REPLACE(c.provider, '_', '-') AND g.provider_game_id = c.game_id
    UNION ALL
    SELECT 'e' || r.id, r.user_id, 'db_esports', 'sports', NULL, NULL,
           COALESCE(r.bet_amount, 0)::numeric,
           (CASE WHEN r.is_settled AND NOT r.is_void THEN COALESCE(r.payout_amount, 0) ELSE 0 END)::numeric,
           CASE WHEN r.is_void OR r.status = '10' THEN 'void'
                WHEN NOT r.is_settled THEN 'pending'
                WHEN COALESCE(r.payout_amount, 0) > COALESCE(r.bet_amount, 0) THEN 'won'
                ELSE 'lost' END,
           COALESCE(r.bet_time, r.created_at)
      FROM dbg_bet_records r
     WHERE r.provider = 'db-esports' AND (COALESCE(r.bet_time, r.created_at) >= $1::timestamptz OR NOT r.is_settled)
    UNION ALL
    SELECT 'l' || l.id, l.user_id, 'db_live', 'live',
           COALESCE(CASE WHEN l.game_type_name ~ '^[ -~]+$' THEN l.game_type_name END, INITCAP(REPLACE(l.game_kind, '_', ' '))), NULL,
           l.bet_amount::numeric,
           (CASE WHEN l.is_settled AND NOT l.is_void THEN GREATEST(l.bet_amount + l.net_amount, 0) ELSE 0 END)::numeric,
           CASE WHEN l.is_void THEN 'void'
                WHEN NOT l.is_settled THEN 'pending'
                WHEN l.net_amount > 0 THEN 'won'
                WHEN l.net_amount = 0 THEN 'void'
                ELSE 'lost' END,
           COALESCE(l.bet_time, l.created_at)
      FROM live_bet_records l
     WHERE COALESCE(l.bet_time, l.created_at) >= $1::timestamptz
       AND NOT EXISTS (SELECT 1 FROM provider_transactions p
                        WHERE p.provider = 'db_live' AND p.provider_tx_id = 'bet:' || l.bet_id)
  )
