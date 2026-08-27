#include <bits/stdc++.h>
#include <ext/pb_ds/assoc_container.hpp>
#include <ext/pb_ds/tree_policy.hpp>
using namespace std;
using namespace __gnu_pbds;
template <class T>
using ordered_set =
    tree<T, null_type, less<T>, rb_tree_tag, tree_order_statistics_node_update>;
#define M_PI 3.14159265358979323846
#define MOD 998244353
#define INF 1000000005
#define NEG_INF -1000000005
#define sz(x) (int)x.size()
#define all(x) x.begin(), x.end()
typedef long long ll;
typedef vector<int> vint;
typedef vector<vint> vvint;
typedef vector<ll> vll;
typedef vector<vll> vvll;
typedef pair<int, int> ipair;
typedef pair<ll, ll> llpair;

void __print(int x) { cerr << x; }
void __print(long x) { cerr << x; }
void __print(long long x) { cerr << x; }
void __print(unsigned x) { cerr << x; }
void __print(unsigned long x) { cerr << x; }
void __print(unsigned long long x) { cerr << x; }
void __print(float x) { cerr << x; }
void __print(double x) { cerr << x; }
void __print(long double x) { cerr << x; }
void __print(char x) { cerr << '\'' << x << '\''; }
void __print(const char *x) { cerr << '\"' << x << '\"'; }
void __print(const string &x) { cerr << '\"' << x << '\"'; }
void __print(bool x) { cerr << (x ? "true" : "false"); }

template <typename T, typename V> void __print(const pair<T, V> &x) {
  cerr << '{';
  __print(x.first);
  cerr << ',';
  __print(x.second);
  cerr << '}';
}
template <typename T> void __print(const T &x) {
  int f = 0;
  cerr << '{';
  for (auto &i : x)
    cerr << (f++ ? "," : ""), __print(i);
  cerr << "}";
}
void _print() { cerr << "]\n"; }
template <typename T, typename... V> void _print(T t, V... v) {
  __print(t);
  if (sizeof...(v))
    cerr << ", ";
  _print(v...);
}
#ifndef ONLINE_JUDGE
#define debug(x...)                                                            \
  cerr << "[" << #x << "] = [";                                                \
  _print(x)
#else
#define debug(x...)
#endif

/*
Author: Koushik Sahu
Created: 08:36:18 PM(20:36:18) IST(+05:30) 19-08-2026 Wed
 */

void solve() {
  int n;
  cin >> n;
  ll p2[n + 1];
  p2[0] = 1;
  for (int i = 1; i <= n; i++) {
    p2[i] = (p2[i - 1] * 2) % MOD;
    p2[i] %= MOD;
  }
  ll a[n];
  for (int i = 0; i < n; i++) cin >> a[i];
  int cnt[105];
  fill_n(cnt, 105, 0);
  for (int i = 0; i < n; i++) {
    cnt[a[i]] += 1;
  }
  ll ans = 0;
  ll pp[105];
  pp[0] = p2[cnt[0]] - 1;
  for (int i = 1; i < 105; i++) {
    pp[i] = pp[i - 1] * (p2[cnt[i]] - 1);
    pp[i] %= MOD;
  }
  for (int i = 0; i < 105; i++) {
    ans += pp[i];
    ans %= MOD;
    if (i == 1) {
      ans += (p2[cnt[i]] - 1);
      ans %= MOD;
    } else if (i > 1) {
      ans += (pp[i - 2] * (p2[cnt[i]] - 1)) % MOD;
      ans %= MOD;
    }
  }
  cout << ans << '\n';
}

int main() {
  ios_base::sync_with_stdio(false);
  cin.tie(NULL);
  int T = 1;
  cin>>T;
  for (int i = 1; i <= T; i++) {
    solve();
  }
  return 0;
}
